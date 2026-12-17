// @dependency-start
// contract implementation
// responsibility Builds immutable, commit-pinned Skill and resource snapshots from an explicit source allowlist.
// upstream implementation ../../../runtime/dispatch/agent-canon/src/catalog/skill_routes.rs supplies canonical Skill metadata
// upstream implementation ../../../runtime/dispatch/agent-canon/src/skill_document_reader.rs supplies bounded UTF-8 chunk semantics
// downstream implementation state.rs activates validated snapshot revisions
// @dependency-end

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

use agent_canon::{
    catalog::skill_routes::{load_skill_route_rules, SkillRoutingRule},
    skill_document_reader::{DocumentChunk, SkillDocumentReader},
};
use pulldown_cmark::{Event, Parser, Tag};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_RESOURCE_BYTES: u64 = 16 * 1024 * 1024;
pub const MAX_SNAPSHOT_BYTES: u64 = 64 * 1024 * 1024;
pub const MAX_SKILL_RESOURCES: usize = 512;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DistributionAllowlist {
    pub version: u32,
    pub skills: Vec<AllowedSkill>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct AllowedSkill {
    pub id: String,
    #[serde(default)]
    pub resources: Vec<String>,
}

#[derive(Debug)]
pub struct SkillSource {
    pub id: String,
    pub purpose: String,
    pub canonical_path: String,
    pub canonical_resource_id: String,
    pub resource_ids: Vec<String>,
    pub source_sha256: String,
    pub size: u64,
}

pub struct SourceDocument {
    pub id: String,
    pub name: String,
    pub source_path: String,
    pub mime_type: &'static str,
    pub sha256: String,
    pub size: u64,
    reader: SkillDocumentReader,
}

impl SourceDocument {
    pub fn bytes(&self) -> &[u8] {
        self.reader.bytes()
    }

    pub fn text(&self) -> &str {
        // Construction validates UTF-8 before a document enters the snapshot.
        std::str::from_utf8(self.bytes()).expect("snapshot documents are UTF-8")
    }

    pub fn chunk(&self, offset: u64, max_bytes: u64) -> Result<DocumentChunk, String> {
        let offset = i128::from(offset);
        let max_bytes = i128::from(max_bytes);
        self.reader
            .chunk(None, offset, max_bytes)
            .map_err(|error| error.to_string())
    }
}

pub struct DistributionSnapshot {
    pub revision: String,
    pub snapshot_revision: String,
    pub skills: Vec<SkillSource>,
    pub resources: Vec<String>,
    documents: BTreeMap<String, Arc<SourceDocument>>,
}

impl DistributionSnapshot {
    pub fn document(&self, id: &str) -> Option<&Arc<SourceDocument>> {
        self.documents.get(id)
    }
}

impl DistributionAllowlist {
    pub fn read(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|error| format!("allowlist_read_failed:{error}"))?;
        let allowlist: Self = serde_json::from_slice(&bytes)
            .map_err(|error| format!("allowlist_invalid_json:{error}"))?;
        allowlist.validate()?;
        Ok(allowlist)
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err("allowlist_version_unsupported".to_owned());
        }
        if self.skills.is_empty() {
            return Err("allowlist_has_no_skills".to_owned());
        }
        let mut skill_ids = BTreeSet::new();
        for skill in &self.skills {
            if !valid_skill_id(&skill.id) {
                return Err(format!("allowlist_skill_id_invalid:{}", skill.id));
            }
            if !skill_ids.insert(skill.id.as_str()) {
                return Err(format!("allowlist_skill_id_duplicate:{}", skill.id));
            }
            let mut paths = BTreeSet::new();
            for path in &skill.resources {
                validate_source_path(path)?;
                if !paths.insert(path.as_str()) {
                    return Err(format!("allowlist_resource_duplicate:{}", path));
                }
            }
            if skill.resources.len() + 1 > MAX_SKILL_RESOURCES {
                return Err(format!("allowlist_skill_resource_limit:{}", skill.id));
            }
        }
        Ok(())
    }
}

pub fn load_snapshot(
    repository: &Path,
    source_ref: &str,
    allowlist: &DistributionAllowlist,
) -> Result<DistributionSnapshot, String> {
    allowlist.validate()?;
    let repository = repository
        .canonicalize()
        .map_err(|error| format!("source_root_invalid:{error}"))?;
    let revision = resolve_revision(&repository, source_ref)?;
    let catalog_bytes = read_git_file(&repository, &revision, "agents/skills/catalog.yaml")?;
    let dependency_bytes = read_git_file(
        &repository,
        &revision,
        "agents/skills/skill-dependencies.yaml",
    )?;
    let rules = load_rules(&catalog_bytes, &dependency_bytes)?;
    build_snapshot(&repository, &revision, rules, allowlist)
}

fn load_rules(catalog: &[u8], dependencies: &[u8]) -> Result<Vec<SkillRoutingRule>, String> {
    let temporary =
        tempfile::tempdir().map_err(|error| format!("catalog_tempdir_failed:{error}"))?;
    let skills = temporary.path().join("agents/skills");
    fs::create_dir_all(&skills).map_err(|error| format!("catalog_tempdir_failed:{error}"))?;
    fs::write(skills.join("catalog.yaml"), catalog)
        .map_err(|error| format!("catalog_tempdir_failed:{error}"))?;
    fs::write(skills.join("skill-dependencies.yaml"), dependencies)
        .map_err(|error| format!("catalog_tempdir_failed:{error}"))?;
    load_skill_route_rules(temporary.path()).map_err(|_| "catalog_invalid".to_owned())
}

fn build_snapshot(
    repository: &Path,
    revision: &str,
    rules: Vec<SkillRoutingRule>,
    allowlist: &DistributionAllowlist,
) -> Result<DistributionSnapshot, String> {
    let rules_by_id: HashMap<&str, &SkillRoutingRule> = rules
        .iter()
        .map(|rule| (rule.skill.as_str(), rule))
        .collect();
    let mut selected = Vec::with_capacity(allowlist.skills.len());
    let mut selected_skill_paths = BTreeMap::new();
    for allowed in &allowlist.skills {
        let rule = rules_by_id
            .get(allowed.id.as_str())
            .ok_or_else(|| format!("allowlist_skill_not_in_catalog:{}", allowed.id))?;
        if rule.purpose.trim().is_empty() {
            return Err(format!("catalog_skill_purpose_missing:{}", rule.skill));
        }
        validate_source_path(&rule.canonical_doc)?;
        if !rule.canonical_doc.starts_with("agents/skills/") {
            return Err(format!("catalog_skill_path_outside_owner:{}", rule.skill));
        }
        selected_skill_paths.insert(rule.canonical_doc.clone(), rule.skill.clone());
        selected.push((allowed, *rule));
    }

    let mut documents = BTreeMap::<String, Arc<SourceDocument>>::new();
    let mut skill_sources = Vec::with_capacity(selected.len());
    let mut path_to_id = BTreeMap::<String, String>::new();
    let mut total_bytes = 0u64;

    for (allowed, rule) in &selected {
        let id = skill_resource_id(&rule.skill);
        let document = read_document(repository, revision, &rule.canonical_doc, &id)?;
        total_bytes = total_bytes
            .checked_add(document.size)
            .ok_or_else(|| "snapshot_size_overflow".to_owned())?;
        path_to_id.insert(rule.canonical_doc.clone(), id.clone());
        skill_sources.push(SkillSource {
            id: rule.skill.clone(),
            purpose: rule.purpose.clone(),
            canonical_path: rule.canonical_doc.clone(),
            canonical_resource_id: id.clone(),
            resource_ids: Vec::new(),
            source_sha256: document.sha256.clone(),
            size: document.size,
        });
        documents.insert(id, Arc::new(document));
        for path in &allowed.resources {
            validate_source_path(path)?;
            let resource_id = file_resource_id(path);
            let document = read_document(repository, revision, path, &resource_id)?;
            total_bytes = total_bytes
                .checked_add(document.size)
                .ok_or_else(|| "snapshot_size_overflow".to_owned())?;
            if path_to_id.contains_key(path) {
                // A shared resource is retained once, with one stable ID.
                total_bytes = total_bytes.saturating_sub(document.size);
                continue;
            }
            path_to_id.insert(path.clone(), resource_id.clone());
            documents.insert(resource_id, Arc::new(document));
        }
    }
    if total_bytes > MAX_SNAPSHOT_BYTES {
        return Err("snapshot_size_limit_exceeded".to_owned());
    }

    let resource_ids_by_path: BTreeMap<String, String> = path_to_id.clone();
    for (allowed, rule) in &selected {
        let skill_id = skill_resource_id(&rule.skill);
        let mut closure = BTreeSet::from([skill_id.clone()]);
        let mut pending = vec![rule.canonical_doc.clone()];
        let available_paths: BTreeSet<&str> = std::iter::once(rule.canonical_doc.as_str())
            .chain(allowed.resources.iter().map(String::as_str))
            .chain(selected_skill_paths.keys().map(String::as_str))
            .collect();
        while let Some(path) = pending.pop() {
            let document_id = resource_ids_by_path
                .get(&path)
                .ok_or_else(|| format!("reference_not_allowlisted:{}", path))?;
            let document = documents
                .get(document_id)
                .ok_or_else(|| "snapshot_document_missing".to_owned())?;
            for destination in relative_markdown_links(document.text())? {
                let linked_path = resolve_relative_path(&path, &destination)?;
                if !available_paths.contains(linked_path.as_str()) {
                    return Err(format!(
                        "reference_not_allowlisted:{}:{}",
                        rule.skill, linked_path
                    ));
                }
                let linked_skill = selected_skill_paths.get(&linked_path);
                let linked_id = if let Some(linked_skill) = linked_skill {
                    skill_resource_id(linked_skill)
                } else {
                    resource_ids_by_path
                        .get(&linked_path)
                        .cloned()
                        .ok_or_else(|| format!("reference_not_allowlisted:{}", linked_path))?
                };
                closure.insert(linked_id);
                if linked_path != path && linked_skill.is_none() && !pending.contains(&linked_path)
                {
                    pending.push(linked_path);
                }
            }
        }
        if closure.len() > MAX_SKILL_RESOURCES {
            return Err(format!("skill_reference_closure_limit:{}", rule.skill));
        }
        let entry = skill_sources
            .iter_mut()
            .find(|skill| skill.id == rule.skill)
            .expect("selected skill entry exists");
        entry.resource_ids = closure.into_iter().collect();
    }

    skill_sources.sort_by(|left, right| left.id.cmp(&right.id));
    let resources = documents.keys().cloned().collect();
    let allowlist_bytes =
        serde_json::to_vec(allowlist).map_err(|_| "allowlist_serialization_failed".to_owned())?;
    let snapshot_revision = format!("{revision}.{}", sha256(&allowlist_bytes));
    Ok(DistributionSnapshot {
        revision: revision.to_owned(),
        snapshot_revision,
        skills: skill_sources,
        resources,
        documents,
    })
}

fn resolve_revision(repository: &Path, source_ref: &str) -> Result<String, String> {
    if !(source_ref.starts_with("refs/heads/") || source_ref.starts_with("refs/remotes/")) {
        return Err("source_ref_must_be_full_branch_ref".to_owned());
    }
    let check = git(repository)
        .args(["check-ref-format", source_ref])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !check.status.success() {
        return Err("source_ref_invalid".to_owned());
    }
    let revision_expression = format!("{source_ref}^{{commit}}");
    let output = git(repository)
        .args([
            "rev-parse",
            "--verify",
            "--end-of-options",
            revision_expression.as_str(),
        ])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !output.status.success() {
        return Err("source_ref_unresolved".to_owned());
    }
    let revision = String::from_utf8(output.stdout)
        .map_err(|_| "source_revision_invalid".to_owned())?
        .trim()
        .to_owned();
    if !valid_revision(&revision) {
        return Err("source_revision_invalid".to_owned());
    }
    Ok(revision)
}

fn read_document(
    repository: &Path,
    revision: &str,
    source_path: &str,
    resource_id: &str,
) -> Result<SourceDocument, String> {
    validate_source_path(source_path)?;
    if !matches!(
        git_file_mode(repository, revision, source_path)?.as_str(),
        "100644" | "100755"
    ) {
        return Err(format!("source_file_not_regular:{}", source_path));
    }

    let object = format!("{revision}:{source_path}");
    let size_output = git(repository)
        .args(["cat-file", "-s", object.as_str()])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !size_output.status.success() {
        return Err(format!("source_file_unavailable:{}", source_path));
    }
    let size = String::from_utf8(size_output.stdout)
        .map_err(|_| "source_file_size_invalid".to_owned())?
        .trim()
        .parse::<u64>()
        .map_err(|_| "source_file_size_invalid".to_owned())?;
    if size > MAX_RESOURCE_BYTES {
        return Err(format!("source_file_size_limit_exceeded:{}", source_path));
    }
    let bytes_output = git(repository)
        .args(["cat-file", "blob", object.as_str()])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !bytes_output.status.success() || bytes_output.stdout.len() as u64 != size {
        return Err(format!("source_file_read_failed:{}", source_path));
    }
    if bytes_output.stdout.is_empty() {
        return Err(format!("source_file_empty:{}", source_path));
    }
    if bytes_output.stdout.contains(&0) {
        return Err(format!("source_file_not_text:{}", source_path));
    }
    let reader = SkillDocumentReader::from_bytes(PathBuf::from(source_path), bytes_output.stdout)
        .map_err(|_| format!("source_file_not_utf8:{}", source_path))?;
    let size = reader.bytes().len() as u64;
    let sha256 = sha256(reader.bytes());
    let name = Path::new(source_path)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "source_file_name_invalid".to_owned())?
        .to_owned();
    let mime_type = if name.ends_with(".md") {
        "text/markdown"
    } else {
        "text/plain"
    };
    Ok(SourceDocument {
        id: resource_id.to_owned(),
        name,
        source_path: source_path.to_owned(),
        mime_type,
        sha256,
        size,
        reader,
    })
}

fn read_git_file(repository: &Path, revision: &str, path: &str) -> Result<Vec<u8>, String> {
    validate_source_path(path)?;
    if !matches!(
        git_file_mode(repository, revision, path)?.as_str(),
        "100644" | "100755"
    ) {
        return Err(format!("source_file_not_regular:{}", path));
    }
    let object = format!("{revision}:{path}");
    let size_output = git(repository)
        .args(["cat-file", "-s", object.as_str()])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !size_output.status.success() {
        return Err(format!("source_file_unavailable:{}", path));
    }
    let size = String::from_utf8(size_output.stdout)
        .map_err(|_| "source_file_size_invalid".to_owned())?
        .trim()
        .parse::<u64>()
        .map_err(|_| "source_file_size_invalid".to_owned())?;
    if size > MAX_RESOURCE_BYTES {
        return Err(format!("source_file_size_limit_exceeded:{}", path));
    }
    let output = git(repository)
        .args(["cat-file", "blob", object.as_str()])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !output.status.success() {
        return Err(format!("source_file_unavailable:{}", path));
    }
    if output.stdout.len() as u64 != size {
        return Err(format!("source_file_read_failed:{}", path));
    }
    Ok(output.stdout)
}

fn git_file_mode(repository: &Path, revision: &str, path: &str) -> Result<String, String> {
    let metadata = git(repository)
        .args(["--literal-pathspecs", "ls-tree", "-z", revision, "--", path])
        .output()
        .map_err(|error| format!("git_unavailable:{error}"))?;
    if !metadata.status.success() {
        return Err(format!("source_file_unavailable:{}", path));
    }
    let record = metadata
        .stdout
        .split(|byte| *byte == 0)
        .find(|record| !record.is_empty())
        .ok_or_else(|| format!("source_file_unavailable:{}", path))?;
    let separator = record
        .iter()
        .position(|byte| *byte == b'\t')
        .ok_or_else(|| "git_tree_entry_invalid".to_owned())?;
    let header = std::str::from_utf8(&record[..separator])
        .map_err(|_| "git_tree_entry_invalid".to_owned())?;
    let listed_path = std::str::from_utf8(&record[separator + 1..])
        .map_err(|_| "git_tree_entry_invalid".to_owned())?;
    if listed_path != path {
        return Err("git_tree_entry_mismatch".to_owned());
    }
    let mut fields = header.split_ascii_whitespace();
    let mode = fields.next().unwrap_or_default();
    let kind = fields.next().unwrap_or_default();
    if kind != "blob" {
        return Err(format!("source_file_not_regular:{}", path));
    }
    Ok(mode.to_owned())
}

fn git(repository: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(repository);
    command
}

fn valid_skill_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && !value.starts_with('_')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !value.starts_with('-')
        && !value.ends_with('-')
}

fn valid_revision(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn validate_source_path(value: &str) -> Result<(), String> {
    if value.is_empty()
        || value.starts_with('/')
        || value.contains('\\')
        || value.contains('\0')
        || value
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(format!("source_path_invalid:{}", value));
    }
    let first = value.split('/').next().unwrap_or_default();
    if first.starts_with('.')
        || matches!(
            first,
            "eval" | "logs" | "private" | "results" | "secrets" | "target" | "tmp"
        )
    {
        return Err(format!("source_path_not_distributable:{}", value));
    }
    Ok(())
}

fn skill_resource_id(skill_id: &str) -> String {
    format!("skill/{skill_id}")
}

fn file_resource_id(path: &str) -> String {
    format!("resource/{}", sha256(path.as_bytes()))
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn relative_markdown_links(body: &str) -> Result<Vec<String>, String> {
    let html_attribute = Regex::new(r#"(?i)(?:href|src)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#)
        .map_err(|_| "html_link_parser_unavailable".to_owned())?;
    let mut destinations = Vec::new();
    for event in Parser::new(body) {
        match event {
            Event::Start(Tag::Link { dest_url, .. })
            | Event::Start(Tag::Image { dest_url, .. }) => destinations.push(dest_url.to_string()),
            Event::Html(fragment) | Event::InlineHtml(fragment) => {
                for captures in html_attribute.captures_iter(&fragment) {
                    if let Some(destination) = captures
                        .get(1)
                        .or_else(|| captures.get(2))
                        .or_else(|| captures.get(3))
                    {
                        destinations.push(destination.as_str().to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    destinations.retain(|destination| is_relative_link(destination));
    Ok(destinations)
}

fn is_relative_link(target: &str) -> bool {
    if target.is_empty() || target.starts_with('#') {
        return false;
    }
    if target.starts_with("//") {
        return false;
    }
    let path = target.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() {
        return false;
    }
    !path.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    })
}

fn resolve_relative_path(source_path: &str, destination: &str) -> Result<String, String> {
    let path = destination.split(['#', '?']).next().unwrap_or_default();
    let decoded = percent_decode(path)?;
    if decoded.contains('\\') || decoded.contains('\0') {
        return Err("source_reference_path_invalid".to_owned());
    }
    let root_relative = decoded.starts_with('/');
    let mut parts = if root_relative {
        Vec::new()
    } else {
        source_path
            .rsplit_once('/')
            .map(|(parent, _)| parent.split('/').map(str::to_owned).collect::<Vec<_>>())
            .unwrap_or_default()
    };
    for part in decoded.trim_start_matches('/').split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("source_reference_escapes_repository".to_owned());
                }
            }
            value => parts.push(value.to_owned()),
        }
    }
    let resolved = parts.join("/");
    validate_source_path(&resolved)?;
    Ok(resolved)
}

fn percent_decode(value: &str) -> Result<String, String> {
    let mut decoded = Vec::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = bytes
                .get(index + 1..index + 3)
                .ok_or_else(|| "source_reference_escape_invalid".to_owned())?;
            let high = (hex_digit(hex[0])
                .ok_or_else(|| "source_reference_escape_invalid".to_owned())?)
                << 4;
            let low =
                hex_digit(hex[1]).ok_or_else(|| "source_reference_escape_invalid".to_owned())?;
            decoded.push(high | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).map_err(|_| "source_reference_path_not_utf8".to_owned())
}

fn hex_digit(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        is_relative_link, load_snapshot, percent_decode, relative_markdown_links,
        resolve_relative_path, validate_source_path, AllowedSkill, DistributionAllowlist,
    };
    use crate::server::SkillMcpServer;
    use crate::state::SharedState;
    use bytes::Bytes;
    use http::{header, Method, Request};
    use http_body_util::{BodyExt, Full};
    use rmcp::transport::streamable_http_server::{
        session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
    };
    use std::sync::Arc;
    use std::{fs, path::Path, process::Command};
    use tempfile::tempdir;

    #[test]
    fn allowlist_rejects_private_and_duplicate_targets() {
        let private = DistributionAllowlist {
            version: 1,
            skills: vec![super::AllowedSkill {
                id: "repo-onboarding".to_owned(),
                resources: vec![".codex/personal/config.toml".to_owned()],
            }],
        };
        assert!(private.validate().is_err());

        let duplicate = DistributionAllowlist {
            version: 1,
            skills: vec![
                super::AllowedSkill {
                    id: "repo-onboarding".to_owned(),
                    resources: vec![],
                },
                super::AllowedSkill {
                    id: "repo-onboarding".to_owned(),
                    resources: vec![],
                },
            ],
        };
        assert!(duplicate.validate().is_err());
    }

    #[test]
    fn source_paths_reject_traversal_and_private_roots() {
        assert!(validate_source_path("agents/skills/repo-onboarding.md").is_ok());
        assert!(validate_source_path("documents/guide.md").is_ok());
        assert!(validate_source_path("../../.aws/credentials").is_err());
        assert!(validate_source_path("eval/results/private.json").is_err());
        assert!(validate_source_path("agents/../.codex/config.toml").is_err());
    }

    #[test]
    fn only_repository_relative_links_need_allowlist_closure() {
        assert!(is_relative_link("../documents/guide.md#setup"));
        assert!(!is_relative_link("https://example.com/guide"));
        assert!(!is_relative_link("mailto:help@example.com"));
        assert!(!is_relative_link("#heading"));
        assert_eq!(
            relative_markdown_links("<a href=\"../documents/guide.md\">guide</a>").unwrap(),
            vec!["../documents/guide.md"]
        );
    }

    #[test]
    fn relative_link_resolution_normalizes_dot_segments_and_percent_escapes() {
        assert_eq!(
            resolve_relative_path("agents/skills/foo.md", "../../documents/a%20b.md#section")
                .unwrap(),
            "documents/a b.md"
        );
        assert!(resolve_relative_path("README.md", "../../outside.md").is_err());
        assert_eq!(percent_decode("a%2Fb.md").unwrap(), "a/b.md");
    }

    #[test]
    fn snapshot_uses_pinned_source_bytes_and_explicit_reference_closure() {
        let root = fixture_repo();
        let allowlist = DistributionAllowlist {
            version: 1,
            skills: vec![AllowedSkill {
                id: "sample-skill".to_owned(),
                resources: vec!["documents/guide.md".to_owned()],
            }],
        };
        let snapshot = load_snapshot(root.path(), "refs/heads/main", &allowlist).unwrap();
        let skill = &snapshot.skills[0];
        assert_eq!(skill.id, "sample-skill");
        assert_eq!(skill.purpose, "A small fixture skill.");
        assert_eq!(
            snapshot
                .document(&skill.canonical_resource_id)
                .unwrap()
                .text(),
            "# Sample Skill\n\nSee [the guide](../../documents/guide.md).\n日本語の本文。\n"
        );
        let resource_id = skill
            .resource_ids
            .iter()
            .find(|resource_id| resource_id.starts_with("resource/"))
            .unwrap();
        let resource = snapshot.document(resource_id).unwrap();
        assert_eq!(resource.text(), "日本語の参考資料。\n");
        assert_eq!(resource.bytes(), "日本語の参考資料。\n".as_bytes());
        let chunk = resource.chunk(0, 6).unwrap();
        assert_eq!(chunk.text, "日本");
        assert!(chunk.next_offset < resource.size as usize);
        assert!(!chunk.file_eof);

        let denied = DistributionAllowlist {
            version: 1,
            skills: vec![AllowedSkill {
                id: "sample-skill".to_owned(),
                resources: vec![],
            }],
        };
        assert!(matches!(
            load_snapshot(root.path(), "refs/heads/main", &denied),
            Err(error) if error.starts_with("reference_not_allowlisted:")
        ));
    }

    #[test]
    fn allowlist_change_invalidates_old_snapshot_even_when_git_commit_is_unchanged() {
        let root = fixture_repo();
        let allowlist_path = root.path().join("distribution-allowlist.json");
        let initial_allowlist = DistributionAllowlist {
            version: 1,
            skills: vec![AllowedSkill {
                id: "sample-skill".to_owned(),
                resources: vec!["documents/guide.md".to_owned()],
            }],
        };
        fs::write(
            &allowlist_path,
            serde_json::to_vec(&initial_allowlist).unwrap(),
        )
        .unwrap();
        let state =
            SharedState::load(root.path(), "refs/heads/main", &allowlist_path, 3600).unwrap();
        let old = state.snapshot(None, None).unwrap();
        let removed_resource = old
            .resources
            .iter()
            .find(|id| id.starts_with("resource/"))
            .unwrap()
            .clone();

        let replacement_allowlist = DistributionAllowlist {
            version: 1,
            skills: vec![AllowedSkill {
                id: "other-skill".to_owned(),
                resources: vec![],
            }],
        };
        fs::write(
            &allowlist_path,
            serde_json::to_vec(&replacement_allowlist).unwrap(),
        )
        .unwrap();
        assert!(state.refresh().unwrap());
        let current = state.snapshot(None, None).unwrap();
        assert_eq!(old.revision, current.revision);
        assert_ne!(old.snapshot_revision, current.snapshot_revision);
        assert!(!current.resources.contains(&removed_resource));
        assert!(matches!(
            state.snapshot(None, Some(&old.snapshot_revision)),
            Err(error) if error.starts_with("revision_expired:")
        ));

        let previous = state.snapshot(None, None).unwrap();
        fs::write(
            root.path().join("agents/skills/other-skill.md"),
            "# Other Skill\n\nUpdated source bytes.\n",
        )
        .unwrap();
        run_git(root.path(), &["add", "agents/skills/other-skill.md"]);
        run_git(
            root.path(),
            &[
                "-c",
                "user.name=AgentCanon test",
                "-c",
                "user.email=agent-canon-test@example.invalid",
                "commit",
                "-m",
                "source update",
            ],
        );
        assert!(state.refresh().unwrap());
        let current = state.snapshot(None, None).unwrap();
        assert_ne!(previous.revision, current.revision);
        assert_eq!(
            state
                .snapshot(None, Some(&previous.snapshot_revision))
                .unwrap()
                .revision,
            previous.revision
        );

        let active_revision = state.status().active_revision;
        run_git(root.path(), &["update-ref", "-d", "refs/heads/main"]);
        assert!(state.refresh().is_err());
        assert!(state.status().stale);
        assert!(state.status().available);
        assert_eq!(
            state.snapshot(None, None).unwrap().revision,
            active_revision
        );
        run_git(
            root.path(),
            &["update-ref", "refs/heads/main", &active_revision],
        );
        assert!(!state.refresh().unwrap());
        assert!(!state.status().stale);
    }

    #[tokio::test]
    async fn streamable_http_resource_read_returns_the_pinned_git_blob_bytes() {
        let root = fixture_repo();
        let allowlist_path = root.path().join("distribution-allowlist.json");
        let allowlist = DistributionAllowlist {
            version: 1,
            skills: vec![AllowedSkill {
                id: "sample-skill".to_owned(),
                resources: vec!["documents/guide.md".to_owned()],
            }],
        };
        fs::write(&allowlist_path, serde_json::to_vec(&allowlist).unwrap()).unwrap();
        let state = Arc::new(
            SharedState::load(root.path(), "refs/heads/main", &allowlist_path, 3600).unwrap(),
        );
        let snapshot = state.snapshot(None, None).unwrap();
        let uri = format!(
            "agentcanon://{}/skill/sample-skill",
            snapshot.snapshot_revision
        );
        let server = SkillMcpServer::new(state.clone());
        let service = StreamableHttpService::new(
            move || Ok(server.clone()),
            Arc::new(LocalSessionManager::default()),
            StreamableHttpServerConfig::default()
                .with_legacy_session_mode(false)
                .with_json_response(true),
        );
        let request_body = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "resources/read",
            "params": {"uri": uri},
        });
        let request = Request::builder()
            .method(Method::POST)
            .uri("http://localhost/mcp")
            .header(header::HOST, "localhost")
            .header(header::ACCEPT, "application/json, text/event-stream")
            .header(header::CONTENT_TYPE, "application/json")
            .header("MCP-Protocol-Version", "2025-06-18")
            .body(Full::new(Bytes::from(request_body.to_string())))
            .unwrap();
        let response = service.handle(request).await;
        assert_eq!(response.status(), http::StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let result: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let read_text = result["result"]["contents"][0]["text"].as_str().unwrap();
        let canonical = snapshot.document("skill/sample-skill").unwrap().bytes();
        assert_eq!(read_text.as_bytes(), canonical);
        assert_eq!(
            result["result"]["contents"][0]["_meta"]["sourceRevision"],
            snapshot.revision
        );
        assert_eq!(
            result["result"]["contents"][0]["_meta"]["snapshotRevision"],
            snapshot.snapshot_revision
        );
    }

    fn fixture_repo() -> tempfile::TempDir {
        let root = tempdir().unwrap();
        fs::create_dir_all(root.path().join("agents/skills")).unwrap();
        fs::create_dir_all(root.path().join("documents")).unwrap();
        fs::write(
            root.path().join("agents/skills/catalog.yaml"),
            "version: 1\nskill_families:\n  - id: sample-skill\n    purpose: A small fixture skill.\n    canonical_doc: agents/skills/sample-skill.md\n    shim: .codex/personal/skills/sample-skill/SKILL.md\n    discovery:\n      name: sample-skill\n      description: A small fixture skill.\n  - id: other-skill\n    purpose: A second fixture skill.\n    canonical_doc: agents/skills/other-skill.md\n    shim: .codex/personal/skills/other-skill/SKILL.md\n    discovery:\n      name: other-skill\n      description: A second fixture skill.\n",
        )
        .unwrap();
        fs::write(
            root.path().join("agents/skills/skill-dependencies.yaml"),
            "version: 1\nskill_dependencies:\n  sample-skill:\n    responsibility_group: fixture\n    required_prerequisites: []\n    routing_candidates: []\n    successors: []\n    order_constraints: []\n    parallel_independent: []\n  other-skill:\n    responsibility_group: fixture\n    required_prerequisites: []\n    routing_candidates: []\n    successors: []\n    order_constraints: []\n    parallel_independent: []\n",
        )
        .unwrap();
        fs::write(
            root.path().join("agents/skills/sample-skill.md"),
            "# Sample Skill\n\nSee [the guide](../../documents/guide.md).\n日本語の本文。\n",
        )
        .unwrap();
        fs::write(
            root.path().join("documents/guide.md"),
            "日本語の参考資料。\n",
        )
        .unwrap();
        fs::write(
            root.path().join("agents/skills/other-skill.md"),
            "# Other Skill\n\nNo supporting resource.\n",
        )
        .unwrap();
        run_git(root.path(), &["init", "--initial-branch=main"]);
        run_git(root.path(), &["add", "agents", "documents"]);
        run_git(
            root.path(),
            &[
                "-c",
                "user.name=AgentCanon test",
                "-c",
                "user.email=agent-canon-test@example.invalid",
                "commit",
                "-m",
                "fixture",
            ],
        );
        root
    }

    fn run_git(root: &Path, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
