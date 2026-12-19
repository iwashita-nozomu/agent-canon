// @dependency-start
// contract implementation
// responsibility Collects and renders read-only AgentCanon improvement-guide and runtime-dashboard evidence.
// upstream implementation eval_archive_paths.rs owns mounted hook/eval archive resolution
// upstream implementation historical_skill_usage.rs owns archived skill-usage JSONL parsing
// upstream implementation prompt_revision_candidates.rs analyzes one explicitly selected completed run observation
// upstream implementation issue_sync.rs owns Issue identity and finding qualification
// upstream implementation runtime_boundary.rs owns external runtime reads and writes
// upstream implementation oat_diagnosis.rs writes local-only score and step-locator artifacts
// downstream implementation main.rs exposes the guide and dashboard CLI routes
// downstream implementation ../../../../../tests/agent_tools/test_generate_agent_improvement_guide.py preserves the guide output contract
// @dependency-end

//! Read-only aggregation and rendering for AgentCanon improvement evidence.

use crate::eval_archive_paths::{hook_result_search_dirs, mounted_log_archive_root};
use crate::historical_skill_usage::read_skill_usage_records;
use crate::issue_sync;
use crate::path_resolution::python_pathlib_glob_paths;
use crate::runtime_boundary::RuntimeArtifactBoundary;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

pub const GUIDE_SELECTOR: &str = "generate-agent-improvement-guide";
const ISSUE_PACKET_DIR: &str = "feedback/issue-packets";
const SKILL_USAGE_FILE: &str = "skill_usage.jsonl";
const MAX_COUNTER_LINES: usize = 20;
const MAX_FAILURE_LINES: usize = 20;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Counter(Vec<(String, u64)>);

impl Counter {
    fn add(&mut self, key: impl Into<String>) {
        self.add_by(key, 1);
    }

    fn add_by(&mut self, key: impl Into<String>, amount: u64) {
        let key = key.into();
        if let Some((_, count)) = self.0.iter_mut().find(|(existing, _)| existing == &key) {
            *count += amount;
        } else {
            self.0.push((key, amount));
        }
    }

    fn get(&self, key: &str) -> u64 {
        self.0
            .iter()
            .find_map(|(name, value)| (name == key).then_some(*value))
            .unwrap_or(0)
    }

    fn total(&self) -> u64 {
        self.0.iter().map(|(_, value)| value).sum()
    }

    fn sorted(&self) -> Vec<(&str, u64)> {
        let mut values = self
            .0
            .iter()
            .map(|(name, count)| (name.as_str(), *count))
            .collect::<Vec<_>>();
        values.sort_by_key(|item| std::cmp::Reverse(item.1));
        values
    }

    fn python_repr(&self) -> String {
        let body = self
            .0
            .iter()
            .map(|(key, value)| {
                format!(
                    "'{}': {}",
                    key.replace('\\', "\\\\").replace('\'', "\\'"),
                    value
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("{{{body}}}")
    }

    fn markdown(&self, limit: usize) -> Vec<String> {
        if self.0.is_empty() {
            return vec!["- none".into()];
        }
        self.sorted()
            .into_iter()
            .take(limit)
            .map(|(name, count)| format!("- `{name}`: `{count}`"))
            .collect()
    }
}

#[derive(Clone, Debug, Default)]
struct EvidenceCounts {
    statuses: Counter,
    failures: Counter,
    files: Counter,
    events: Counter,
    namespaces: Counter,
    tools: Counter,
    skills: Counter,
    candidate_skills: Counter,
    candidate_workflows: Counter,
    candidate_tools: Counter,
    skill_events: Counter,
    skill_sources: Counter,
    feedback_labels: Counter,
    feedback_targets: Counter,
    feedback_actions: Counter,
    checker_targets: Counter,
    failure_targets: Counter,
    quality: Counter,
}

#[derive(Clone, Debug)]
struct Evidence {
    root: PathBuf,
    issue_refs: Vec<String>,
    pending_issue_packet_count: usize,
    unnumbered_pending_issue_packet_count: usize,
    knowledge_entries: BTreeMap<String, u64>,
    records: Vec<(PathBuf, Value)>,
    oat_diagnoses: Vec<Value>,
    counts: EvidenceCounts,
}

#[derive(Clone, Debug)]
struct Options {
    root: PathBuf,
    runtime_root: Option<PathBuf>,
    observation: Option<PathBuf>,
    output: PathBuf,
    output_mode: u32,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        root: env::current_dir().map_err(|error| error.to_string())?,
        runtime_root: None,
        observation: None,
        output: "reports/agent-improvement-guide/agent-improvement-guide.md".into(),
        output_mode: 0o600,
    };
    let mut index = 0;
    while index < args.len() {
        let token = &args[index];
        if token == "-h" || token == "--help" {
            return Err(String::new());
        }
        let (name, inline) = token
            .split_once('=')
            .map_or((token.as_str(), None), |(name, value)| (name, Some(value)));
        let value = if let Some(value) = inline {
            value.to_owned()
        } else {
            index += 1;
            args.get(index)
                .filter(|value| !value.starts_with('-'))
                .cloned()
                .ok_or_else(|| format!("argument {name}: expected one argument"))?
        };
        match name {
            "--root" => options.root = PathBuf::from(value),
            "--runtime-root" => options.runtime_root = Some(PathBuf::from(value)),
            "--observation" => options.observation = Some(PathBuf::from(value)),
            "--out" | "--output" => options.output = PathBuf::from(value),
            "--output-mode" => {
                options.output_mode = match value.as_str() {
                    "600" => 0o600,
                    "644" => 0o644,
                    _ => return Err("argument --output-mode: choose from 600, 644".into()),
                }
            }
            _ => return Err(format!("unrecognized argument: {name}")),
        }
        index += 1;
    }
    Ok(options)
}

fn known_skill_ids(root: &Path) -> BTreeSet<String> {
    let mut skills = BTreeSet::new();
    for pattern in [
        root.join(".codex/personal/skills/*/SKILL.md"),
        root.join("agents/skills/*.md"),
    ] {
        if let Ok(paths) = python_pathlib_glob_paths(&pattern.to_string_lossy()) {
            for path in paths {
                if path.file_name().and_then(|name| name.to_str()) == Some("README.md") {
                    continue;
                }
                let id = if path.file_name().and_then(|name| name.to_str()) == Some("SKILL.md") {
                    path.parent().and_then(Path::file_name)
                } else {
                    path.file_stem()
                };
                if let Some(id) = id.and_then(|value| value.to_str()) {
                    skills.insert(id.to_owned());
                }
            }
        }
    }
    skills
}

fn values(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(value)) if !value.is_empty() => vec![value.clone()],
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

#[derive(Clone, Debug, Default)]
struct PendingIssuePackets {
    issue_refs: Vec<String>,
    packet_count: usize,
    unnumbered_count: usize,
}

fn pending_issue_packets(roots: impl IntoIterator<Item = PathBuf>) -> PendingIssuePackets {
    let mut paths = BTreeSet::new();
    for root in roots {
        let directory = root.join(ISSUE_PACKET_DIR).join("pending");
        let Ok(found) = python_pathlib_glob_paths(&directory.join("*.json").to_string_lossy())
        else {
            continue;
        };
        paths.extend(found);
    }
    let mut pending = PendingIssuePackets::default();
    let mut refs = BTreeSet::new();
    for path in paths {
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        if value.get("schema").and_then(Value::as_str) != Some(issue_sync::PACKET)
            || value.get("status").and_then(Value::as_str) != Some("pending")
        {
            continue;
        }
        let Some(repository) = value.get("repository").and_then(Value::as_str) else {
            continue;
        };
        let Ok(repository) = issue_sync::repo_path(repository) else {
            continue;
        };
        let body_locator = value
            .get("body_locator")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty());
        let body_digest = value
            .get("body_digest")
            .and_then(Value::as_str)
            .and_then(|value| value.strip_prefix("sha256:"))
            .is_some_and(|value| {
                value.len() == 64
                    && value
                        .bytes()
                        .all(|value| value.is_ascii_digit() || (b'a'..=b'f').contains(&value))
            });
        if !body_locator || !body_digest {
            continue;
        }
        pending.packet_count += 1;
        let reference = value
            .get("issue_url")
            .and_then(Value::as_str)
            .and_then(|url| issue_sync::reference(url, &repository).ok())
            .filter(|reference| reference.repo == repository)
            .or_else(|| {
                value
                    .get("number")
                    .and_then(Value::as_str)
                    .and_then(|number| issue_sync::reference(number, &repository).ok())
            });
        if let Some(reference) = reference {
            refs.insert(reference.url);
        } else {
            pending.unnumbered_count += 1;
        }
    }
    pending.issue_refs = refs.into_iter().collect();
    pending
}

fn add_pending_issue_packets(root: &Path, runtime_root: Option<&Path>) -> PendingIssuePackets {
    let mut roots = BTreeSet::new();
    if let Some(configured) = env::var_os("AGENT_CANON_LOG_ROOT") {
        roots.insert(PathBuf::from(configured));
    }
    if let Ok(archive) = mounted_log_archive_root(root, runtime_root) {
        roots.insert(archive);
    }
    pending_issue_packets(roots)
}

fn knowledge_entries() -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    let key = "agent-canon-log/knowledge".to_owned();
    let count = env::var_os("AGENT_CANON_LOG_ROOT")
        .map(PathBuf::from)
        .map(|root| root.join("knowledge/topics/*/candidate.md"))
        .and_then(|pattern| python_pathlib_glob_paths(&pattern.to_string_lossy()).ok())
        .map_or(0, |paths| paths.len() as u64);
    counts.insert(key, count);
    counts
}

fn hook_paths(
    requested_root: &Path,
    source_root: &Path,
    runtime_root: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = BTreeSet::new();
    for directory in hook_result_search_dirs(requested_root, source_root, runtime_root)? {
        if let Ok(entries) = fs::read_dir(&directory) {
            for entry in entries.flatten() {
                if entry.path().extension().and_then(|value| value.to_str()) == Some("jsonl") {
                    paths.insert(entry.path());
                }
            }
        }
        let pattern = directory.join("**/*.jsonl");
        if let Ok(nested) = python_pathlib_glob_paths(&pattern.to_string_lossy()) {
            paths.extend(nested);
        }
    }
    Ok(paths.into_iter().collect())
}

fn hook_epoch(entry: &Value) -> Option<i64> {
    let timestamp = str_field(entry, "timestamp");
    let normalized = timestamp.strip_suffix('Z').unwrap_or(timestamp);
    if normalized.is_empty() {
        return None;
    }
    // Accept the canonical UTC timestamps emitted by the hook writer.
    let normalized_timestamp;
    let value = if timestamp.ends_with('Z') {
        normalized_timestamp = format!("{}+00:00", normalized);
        normalized_timestamp.as_str()
    } else {
        timestamp
    };
    let parsed =
        time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339).ok()?;
    Some(parsed.unix_timestamp())
}

fn selected_hook_record(path: &Path, entry: &Value, cutoff: Option<i64>) -> bool {
    cutoff.is_none_or(|cutoff| {
        hook_epoch(entry).map_or_else(|| is_recent(path, Some(cutoff)), |epoch| epoch >= cutoff)
    })
}

fn oat_diagnosis_epoch(entry: &Value) -> Option<i64> {
    hook_epoch(&json!({"timestamp": str_field(entry, "created_at")}))
}

fn source_epoch(root: &Path, skill: &str) -> Option<i64> {
    let slug = skill.strip_prefix('$').unwrap_or(skill);
    let paths = [
        PathBuf::from(format!(".codex/personal/skills/{slug}/SKILL.md")),
        PathBuf::from(format!("agents/skills/{slug}.md")),
    ];
    let existing = paths
        .iter()
        .filter(|path| root.join(path).exists())
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    if existing.is_empty() {
        return None;
    }
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(root)
        .args(["log", "-1", "--format=%ct", "--"]);
    command.args(existing);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

fn field_values(entry: &Value, field: &str) -> Vec<String> {
    values(entry.get(field))
}

fn add_quality(counts: &mut EvidenceCounts, key: &str) {
    counts.quality.add(key.to_owned());
}

fn add_malformed_hook_lines(
    counts: &mut EvidenceCounts,
    file_name: &str,
    invalid_json: u64,
    non_object: u64,
) {
    for (status, amount) in [
        ("invalid_json", invalid_json),
        ("invalid_entry", non_object),
    ] {
        if amount == 0 {
            continue;
        }
        counts.files.add_by(file_name.to_owned(), amount);
        counts.statuses.add_by(status, amount);
        counts.quality.add_by(status, amount);
    }
}

fn checker_executable(value: &str) -> bool {
    value.ends_with("readability.py")
        || value.ends_with("oop_readability_check.py")
        || matches!(value, "oop-python-readability" | "oop-cpp-readability")
        || matches!(value, "pyright" | "ruff")
        || value.ends_with("/pyright")
        || value.ends_with("/ruff")
}

const OPTION_VALUE_FLAGS: &[&str] = &[
    "--config",
    "--output",
    "--format",
    "--root",
    "--mode",
    "--report-out",
    "--timeout",
    "--project",
    "--pythonversion",
    "--python-platform",
    "--level",
    "--select",
    "--ignore",
    "--target-version",
    "--exclude",
    "--include",
    "--baseline",
    "--evidence",
];

const CHECKER_SUFFIXES: &[&str] = &[
    ".c", ".cc", ".cpp", ".h", ".hpp", ".json", ".md", ".py", ".rs", ".toml", ".yaml", ".yml",
];

fn command_targets(command: &[String]) -> Vec<String> {
    let mut output = Vec::new();
    let mut skip_next = false;
    for token in command {
        if skip_next {
            skip_next = false;
            continue;
        }
        if OPTION_VALUE_FLAGS.contains(&token.as_str()) {
            skip_next = true;
            continue;
        }
        if checker_executable(token) || token.starts_with('-') {
            continue;
        }
        if token.contains('/')
            && CHECKER_SUFFIXES
                .iter()
                .any(|suffix| token.ends_with(suffix))
        {
            output.push(token.clone());
        }
    }
    output
}

fn add_hook_entry(
    counts: &mut EvidenceCounts,
    path: &Path,
    entry: &Value,
    known_skills: &BTreeSet<String>,
    reset_epochs: &mut BTreeMap<String, Option<i64>>,
    source_root: &Path,
) {
    if str_field(entry, "hook_run_id").is_empty() {
        add_quality(counts, "missing_hook_run_id");
    }
    if str_field(entry, "payload_fingerprint").is_empty() {
        add_quality(counts, "missing_payload_fingerprint");
    }
    let namespace = str_field(entry, "hook_log_namespace");
    if namespace.is_empty() {
        add_quality(counts, "missing_hook_log_namespace");
    } else {
        counts.namespaces.add(namespace.to_owned());
    }
    let status = if str_field(entry, "status").is_empty()
        && path.file_name().and_then(|v| v.to_str()) == Some(SKILL_USAGE_FILE)
    {
        "pass"
    } else if str_field(entry, "status").is_empty() {
        "unknown"
    } else {
        str_field(entry, "status")
    };
    counts.statuses.add(status.to_owned());
    let event = if str_field(entry, "event").is_empty() {
        "missing_event"
    } else {
        str_field(entry, "event")
    };
    counts.events.add(event.to_owned());
    if matches!(event, "UnknownHookEvent" | "missing_event") {
        add_quality(counts, "unknown_event");
    }
    if entry.get("event_declared") == Some(&Value::Bool(false)) {
        add_quality(counts, "missing_declared_event");
    }
    if entry.get("payload_empty") == Some(&Value::Bool(true)) {
        add_quality(counts, "empty_payload");
    }
    let payload_status = str_field(entry, "payload_status");
    if !payload_status.is_empty() && payload_status != "valid" {
        add_quality(counts, &format!("payload_status:{payload_status}"));
    }
    let fingerprint = str_field(entry, "failure_fingerprint");
    if status == "fail" && !fingerprint.is_empty() {
        counts.failures.add(fingerprint.to_owned());
    }
    if status == "fail" && fingerprint.is_empty() {
        add_quality(counts, "failed_entry_without_failure_fingerprint");
    }
    let tool_name = str_field(entry, "tool_name");
    if !tool_name.is_empty() {
        counts.tools.add(tool_name.to_owned());
    }
    for command_entry in entry
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let command = command_entry
            .get("command")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if command.iter().any(|value| checker_executable(value)) {
            for target in command_targets(&command) {
                counts.checker_targets.add(target);
            }
        }
    }
    if status == "fail" {
        let Some(commands) = entry.get("commands").and_then(Value::as_array) else {
            add_quality(counts, "failed_entry_without_commands");
            return;
        };
        let mut saw_failed = false;
        for command_entry in commands {
            let code = command_entry
                .get("returncode")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            if code == 0 {
                continue;
            }
            saw_failed = true;
            if str_field(command_entry, "output_snippet").is_empty() {
                add_quality(counts, "failed_command_without_output_snippet");
            }
            let command = command_entry
                .get("command")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>();
            for target in command_targets(&command) {
                counts.failure_targets.add(target);
            }
        }
        if !saw_failed {
            add_quality(counts, "failed_entry_without_failed_command");
        }
    }
    if path.file_name().and_then(|value| value.to_str()) != Some(SKILL_USAGE_FILE) {
        return;
    }
    let sources = field_values(entry, "skill_source_fields");
    if sources.is_empty() {
        add_quality(counts, "missing_skill_source_fields");
    } else {
        for source in &sources {
            counts.skill_sources.add(source.clone());
        }
    }
    if entry.get("observed_text_field_count").is_none() {
        add_quality(counts, "missing_observed_text_field_count");
    }
    let trusted = sources.is_empty()
        || sources.iter().any(|source| {
            matches!(
                source.as_str(),
                "prompt" | "last_assistant_message" | "message"
            )
        });
    let entry_epoch = hook_epoch(entry);
    let in_skill_window = |skill: &str, resets: &mut BTreeMap<String, Option<i64>>| {
        let reset = *resets
            .entry(skill.to_owned())
            .or_insert_with(|| source_epoch(source_root, skill));
        match (entry_epoch, reset) {
            (_, None) | (None, _) => true,
            (Some(epoch), Some(reset)) => epoch >= reset,
        }
    };
    for skill in field_values(entry, "candidate_skills") {
        if in_skill_window(&skill, reset_epochs) {
            counts.candidate_skills.add(skill);
        } else {
            add_quality(
                counts,
                &format!("skill_routing_signal_before_cutover_ignored:{skill}"),
            );
            add_quality(counts, "skill_routing_signal_before_cutover_ignored");
        }
    }
    for workflow in field_values(entry, "candidate_workflows") {
        counts.candidate_workflows.add(workflow);
    }
    for tool in field_values(entry, "candidate_tools") {
        counts.candidate_tools.add(tool);
    }
    for label in field_values(entry, "feedback_labels") {
        counts.feedback_labels.add(label);
    }
    for target in field_values(entry, "feedback_targets") {
        let skill_target = target.strip_prefix("skill:");
        if let Some(skill) = skill_target {
            if !trusted {
                add_quality(counts, "tool_input_skill_feedback_target_ignored");
                continue;
            }
            if !known_skills.is_empty() && !known_skills.contains(skill) {
                add_quality(counts, "noncanonical_skill_feedback_target_ignored");
                add_quality(
                    counts,
                    &format!("noncanonical_skill_feedback_target_ignored:{skill}"),
                );
                continue;
            }
            if !in_skill_window(skill, reset_epochs) {
                add_quality(counts, "skill_routing_signal_before_cutover_ignored");
                add_quality(
                    counts,
                    &format!("skill_routing_signal_before_cutover_ignored:{skill}"),
                );
                continue;
            }
        }
        counts.feedback_targets.add(target);
    }
    let action = str_field(entry, "feedback_action");
    if !action.is_empty() {
        counts.feedback_actions.add(action.to_owned());
    }
    if entry.get("prompt_feedback_detected") == Some(&Value::Bool(true))
        && field_values(entry, "feedback_labels").is_empty()
    {
        add_quality(counts, "feedback_detected_without_labels");
    }
    let skill_selection_kind = str_field(entry, "skill_selection_kind");
    let skill_observation_status = str_field(entry, "skill_observation_status");
    let skill_usage_unobserved = match skill_observation_status {
        "observed" => false,
        "unknown" => true,
        _ => matches!(skill_selection_kind, "requested_skill" | "declared_skill"),
    };
    if skill_usage_unobserved {
        add_quality(counts, "skill_usage_unobserved");
    }
    let skills = if skill_usage_unobserved {
        Vec::new()
    } else {
        field_values(entry, "skills")
    };
    let has_candidates = !field_values(entry, "candidate_skills").is_empty()
        || !field_values(entry, "candidate_workflows").is_empty()
        || !field_values(entry, "candidate_tools").is_empty()
        || !field_values(entry, "feedback_labels").is_empty();
    let mut accepted = Vec::new();
    for skill in skills {
        if !trusted {
            add_quality(counts, "tool_input_skill_usage_ignored");
            add_quality(counts, &format!("tool_input_skill_usage_ignored:{skill}"));
            continue;
        }
        if !known_skills.is_empty() && !known_skills.contains(&skill) {
            add_quality(counts, "noncanonical_skill_usage_ignored");
            add_quality(counts, &format!("noncanonical_skill_usage_ignored:{skill}"));
            continue;
        }
        if in_skill_window(&skill, reset_epochs) {
            accepted.push(skill);
        } else {
            add_quality(counts, "skill_routing_signal_before_cutover_ignored");
            add_quality(
                counts,
                &format!("skill_routing_signal_before_cutover_ignored:{skill}"),
            );
        }
    }
    if accepted.is_empty() && !has_candidates && !skill_usage_unobserved {
        add_quality(counts, "empty_skill_usage");
    }
    for skill in accepted {
        counts.skills.add(skill.clone());
        counts.skill_events.add(format!("{skill}@{event}"));
    }
}

fn collect_evidence(
    requested_root: &Path,
    runtime_root: Option<&Path>,
    cutoff: Option<i64>,
) -> Result<Evidence, String> {
    let root = fs::canonicalize(requested_root)
        .map_err(|error| format!("resolve source root: {error}"))?;
    let hook_files = match hook_paths(requested_root, &root, runtime_root) {
        Ok(paths) => paths,
        Err(error) if error.starts_with("AgentCanon log archive root is required;") => Vec::new(),
        Err(error) => return Err(error),
    };
    let known = known_skill_ids(&root);
    let mut counts = EvidenceCounts::default();
    let mut reset_epochs = BTreeMap::new();
    let mut records = Vec::new();
    for path in &hook_files {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("");
        if name == SKILL_USAGE_FILE {
            let imported = read_skill_usage_records(path)?;
            add_malformed_hook_lines(
                &mut counts,
                name,
                imported.malformed_json_lines,
                imported.non_object_lines,
            );
            for entry in imported.records {
                if selected_hook_record(path, &entry, cutoff) {
                    counts.files.add(name.to_owned());
                    records.push((path.clone(), entry.clone()));
                    add_hook_entry(&mut counts, path, &entry, &known, &mut reset_epochs, &root);
                }
            }
            continue;
        }
        let text = fs::read_to_string(path)
            .map_err(|error| format!("read hook log {}: {error}", path.display()))?;
        let mut invalid_json = 0;
        let mut non_object = 0;
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            match serde_json::from_str::<Value>(line) {
                Ok(value @ Value::Object(_)) => {
                    if selected_hook_record(path, &value, cutoff) {
                        counts.files.add(name.to_owned());
                        records.push((path.clone(), value.clone()));
                        add_hook_entry(&mut counts, path, &value, &known, &mut reset_epochs, &root);
                    }
                }
                Ok(_) => non_object += 1,
                Err(_) => invalid_json += 1,
            }
        }
        add_malformed_hook_lines(&mut counts, name, invalid_json, non_object);
    }
    let pending_issue_packets = add_pending_issue_packets(requested_root, runtime_root);
    let oat_diagnoses = read_oat_diagnoses(&root, runtime_root, &mut counts)?;
    Ok(Evidence {
        root,
        issue_refs: pending_issue_packets.issue_refs,
        pending_issue_packet_count: pending_issue_packets.packet_count,
        unnumbered_pending_issue_packet_count: pending_issue_packets.unnumbered_count,
        knowledge_entries: knowledge_entries(),
        records,
        oat_diagnoses,
        counts,
    })
}

fn read_oat_diagnoses(
    source_root: &Path,
    runtime_root: Option<&Path>,
    counts: &mut EvidenceCounts,
) -> Result<Vec<Value>, String> {
    let Some(runtime_root) = runtime_root else {
        return Ok(Vec::new());
    };
    let boundary = crate::runtime_boundary::RuntimeArtifactBoundary::for_source(
        source_root,
        Some(runtime_root),
        false,
    )?;
    let Some(bytes) =
        boundary.read_bytes(Path::new("eval-results/oat-step-diagnosis/diagnoses.jsonl"))?
    else {
        return Ok(Vec::new());
    };
    let mut diagnoses = Vec::new();
    for line in bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let parsed = serde_json::from_slice::<Value>(line).ok();
        let Some(value) = parsed.and_then(project_oat_diagnosis) else {
            counts.quality.add("invalid_oat_diagnosis_entry");
            continue;
        };
        diagnoses.push(value);
    }
    Ok(diagnoses)
}

fn project_oat_baseline_steps(value: &Value, method: &str) -> Option<Vec<Value>> {
    value
        .get("baselines")?
        .get(method)?
        .get("steps")?
        .as_array()?
        .iter()
        .filter(|step| step.get("selected") == Some(&Value::Bool(true)))
        .map(|step| {
            Some(json!({
                "step_id": step.get("step_id")?.as_str()?,
                "score": step.get("score")?.as_f64()?,
                "threshold": step.get("threshold")?.as_f64()?,
                "evidence_locator": step.get("evidence_locator")?.as_str()?,
            }))
        })
        .collect()
}

fn project_eval_metrics(value: &Value) -> Option<Value> {
    let status = value.get("status")?.as_str()?;
    if ![
        "complete",
        "incomplete_coverage",
        "labels_unavailable",
        "no_positive_labels",
        "no_scored_steps",
        "outcome_unknown",
    ]
    .contains(&status)
    {
        return None;
    }
    Some(json!({
        "status": status,
        "step_precision": value.get("step_precision").and_then(Value::as_f64),
        "step_recall": value.get("step_recall").and_then(Value::as_f64),
        "step_f1": value.get("step_f1").and_then(Value::as_f64),
        "step_auprc": value.get("step_auprc").and_then(Value::as_f64),
        "normal_run_false_alarm": value.get("normal_run_false_alarm").and_then(Value::as_bool),
        "normal_step_false_positive_rate": value.get("normal_step_false_positive_rate").and_then(Value::as_f64),
        "annotations_available": value.get("annotations_available").and_then(Value::as_bool),
    }))
}

fn project_normal_detection(value: &Value) -> Option<Value> {
    if value.is_null() {
        return Some(Value::Null);
    }
    let result = |method: &str| -> Option<Value> {
        let value = value.get(method)?;
        Some(json!({
            "complete_normal_runs": value.get("complete_normal_runs")?.as_u64()?,
            "normal_runs_with_candidates": value.get("normal_runs_with_candidates")?.as_u64()?,
            "normal_run_false_alarm_rate": value.get("normal_run_false_alarm_rate").and_then(Value::as_f64),
            "scored_normal_steps": value.get("scored_normal_steps")?.as_u64()?,
            "selected_normal_steps": value.get("selected_normal_steps")?.as_u64()?,
            "normal_step_false_positive_rate": value.get("normal_step_false_positive_rate").and_then(Value::as_f64),
        }))
    };
    let llm_status = value.get("llm_review")?.get("status")?.as_str()?;
    Some(json!({
        "oat": result("oat")?,
        "status_rule": result("status_rule")?,
        "simple_representation": result("simple_representation")?,
        "llm_review": {"status": llm_status},
    }))
}

fn project_failure_summary(value: &Value) -> Option<Value> {
    let result = |method: &str| -> Option<Value> {
        let value = value.get(method)?;
        let status = value.get("status")?.as_str()?;
        if !["complete", "unavailable"].contains(&status) {
            return None;
        }
        Some(json!({
            "status": status,
            "annotated_failure_runs": value.get("annotated_failure_runs")?.as_u64()?,
            "evaluated_failure_runs": value.get("evaluated_failure_runs")?.as_u64()?,
            "macro_step_precision": value.get("macro_step_precision").and_then(Value::as_f64),
            "macro_step_recall": value.get("macro_step_recall").and_then(Value::as_f64),
            "macro_step_f1": value.get("macro_step_f1").and_then(Value::as_f64),
            "macro_step_auprc": value.get("macro_step_auprc").and_then(Value::as_f64),
        }))
    };
    Some(json!({
        "oat": result("oat")?,
        "status_rule": result("status_rule")?,
        "simple_representation": result("simple_representation")?,
        "llm_review": {"status": value.get("llm_review")?.get("status")?.as_str()?},
    }))
}

fn project_oat_diagnosis(value: Value) -> Option<Value> {
    if value.get("schema")?.as_str()? != "agent_canon.oat_diagnosis.v1"
        || !matches!(value.get("status")?.as_str()?, "complete" | "partial")
        || !matches!(
            value.get("mode")?.as_str()?,
            "failure_attribution" | "detection"
        )
        || value.get("upstream")?.get("repository")?.as_str()? != "deeplearning-wisc/OAT"
        || oat_diagnosis_epoch(&value).is_none()
    {
        return None;
    }
    let targets = value
        .get("targets")?
        .as_array()?
        .iter()
        .map(|target| {
            let steps = target.get("steps")?.as_array()?;
            let selected = steps
                .iter()
                .filter(|step| step.get("selected") == Some(&Value::Bool(true)))
                .map(|step| {
                    Some(json!({
                        "step_id": step.get("step_id")?.as_str()?,
                        "score": step.get("score")?.as_f64()?,
                        "threshold": step.get("threshold")?.as_f64()?,
                        "evidence_locator": step.get("evidence_locator")?.as_str()?,
                    }))
                })
                .collect::<Option<Vec<_>>>()?;
            let unknown_step_ids = target.get("unknown_step_ids")?.as_array()?;
            let unknown_steps = target
                .get("unknown_steps")?
                .as_array()?
                .iter()
                .map(|step| {
                    Some(json!({
                        "step_id": step.get("step_id")?.as_str()?,
                        "reason": step.get("reason")?.as_str()?,
                        "evidence_locator": step.get("evidence_locator")?.as_str().unwrap_or(""),
                    }))
                })
                .collect::<Option<Vec<_>>>()?;
            let evaluation = target.get("evaluation")?;
            let evaluation = project_eval_metrics(evaluation)?;
            let baseline_evaluation = target.get("baseline_evaluation")?;
            let status_rule_evaluation =
                project_eval_metrics(baseline_evaluation.get("status_rule")?)?;
            let simple_representation_evaluation =
                project_eval_metrics(baseline_evaluation.get("simple_representation")?)?;
            let status_rule_selected_steps = project_oat_baseline_steps(target, "status_rule")?;
            let simple_representation_selected_steps =
                project_oat_baseline_steps(target, "simple_representation")?;
            if target.get("selected_step_count")?.as_u64()? != selected.len() as u64
                || target.get("original_step_count")?.as_u64()?
                    != target.get("scored_step_count")?.as_u64()? + unknown_step_ids.len() as u64
                || (unknown_step_ids.is_empty()
                    != (target.get("coverage")?.as_str()? == "complete"))
                || unknown_steps.len() != unknown_step_ids.len()
            {
                return None;
            }
            Some(json!({
                "run_id": target.get("run_id")?.as_str()?,
                "outcome": target.get("outcome")?.as_str()?,
                "rubric_id": target.get("rubric_id")?.as_str()?,
                "outcome_locator": target.get("outcome_locator")?.as_str()?,
                "coverage": target.get("coverage")?.as_str()?,
                "original_step_count": target.get("original_step_count")?.as_u64()?,
                "scored_step_count": target.get("scored_step_count")?.as_u64()?,
                "unknown_step_ids": unknown_step_ids,
                "unknown_steps": unknown_steps,
                "selected_step_count": target.get("selected_step_count")?.as_u64()?,
                "selected_steps": selected,
                "evaluation": evaluation,
                "baseline_evaluation": {
                    "status_rule": status_rule_evaluation,
                    "simple_representation": simple_representation_evaluation,
                },
                "baseline_selected_steps": {
                    "status_rule": status_rule_selected_steps,
                    "simple_representation": simple_representation_selected_steps,
                },
            }))
        })
        .collect::<Option<Vec<_>>>()?;
    let coverage = value.get("coverage_summary")?;
    let normal_detection = value.get("normal_detection_summary")?;
    let failure_summary = value.get("failure_attribution_summary")?;
    let baselines = value.get("baselines")?;
    let coverage_summary = json!({
        "target_runs": coverage.get("target_runs")?.as_u64()?,
        "complete_target_runs": coverage.get("complete_target_runs")?.as_u64()?,
        "partial_target_runs": coverage.get("partial_target_runs")?.as_u64()?,
        "original_steps": coverage.get("original_steps")?.as_u64()?,
        "scored_steps": coverage.get("scored_steps")?.as_u64()?,
        "unknown_steps": coverage.get("unknown_steps")?.as_u64()?,
        "step_coverage": coverage.get("step_coverage").and_then(Value::as_f64),
    });
    let normal_detection_summary = project_normal_detection(normal_detection)?;
    let failure_attribution_summary = project_failure_summary(failure_summary)?;
    let baseline_summary = json!({
        "status_rule": {
            "method": baselines.get("status_rule")?.get("method")?.as_str()?,
            "threshold": baselines.get("status_rule")?.get("threshold")?.as_f64()?,
        },
        "simple_representation": {
            "method": baselines.get("simple_representation")?.get("method")?.as_str()?,
            "revision": baselines.get("simple_representation")?.get("revision")?.as_str()?,
            "threshold": baselines.get("simple_representation")?.get("threshold")?.as_f64()?,
            "fallback_min_detections": baselines.get("simple_representation")?.get("fallback_min_detections")?.as_u64()?,
        },
        "llm_review": {"status": baselines.get("llm_review")?.get("status")?.as_str()?},
    });
    Some(json!({
        "diagnostic_id": value.get("diagnostic_id")?.as_str()?,
        "created_at": value.get("created_at")?.as_str()?,
        "status": value.get("status")?.as_str()?,
        "mode": value.get("mode")?.as_str()?,
        "upstream_revision": value.get("upstream")?.get("revision")?.as_str()?,
        "model_revision": value.get("model")?.get("revision")?.as_str()?,
        "calibration_revision": value.get("calibration")?.get("revision")?.as_str()?,
        "coverage_summary": coverage_summary,
        "normal_detection_summary": normal_detection_summary,
        "failure_attribution_summary": failure_attribution_summary,
        "baselines": baseline_summary,
        "targets": targets,
    }))
}

fn evidence_summary_lines(evidence: &Evidence) -> Vec<String> {
    let c = &evidence.counts;
    vec![
        format!("- evidence_root: `{}`", evidence.root.display()),
        format!("- github_issue_refs: `{}`", evidence.issue_refs.len()),
        format!(
            "- pending_issue_packet_count: `{}`",
            evidence.pending_issue_packet_count
        ),
        format!(
            "- unnumbered_pending_issue_packet_count: `{}`",
            evidence.unnumbered_pending_issue_packet_count
        ),
        format!(
            "- knowledge_entries: `{}`",
            evidence.knowledge_entries.values().sum::<u64>()
        ),
        format!("- hook_status_counts: `{}`", c.statuses.python_repr()),
        format!("- hook_file_counts: `{}`", c.files.python_repr()),
        format!("- hook_event_counts: `{}`", c.events.python_repr()),
        format!("- hook_namespace_counts: `{}`", c.namespaces.python_repr()),
        format!("- hook_tool_counts: `{}`", c.tools.python_repr()),
        format!("- skill_usage_counts: `{}`", c.skills.python_repr()),
        format!(
            "- skill_usage_observation_status: `{}`",
            if c.skills.total() == 0 {
                "unknown"
            } else {
                "observed"
            }
        ),
        format!(
            "- prompt_candidate_skill_counts: `{}`",
            c.candidate_skills.python_repr()
        ),
        format!(
            "- prompt_candidate_workflow_counts: `{}`",
            c.candidate_workflows.python_repr()
        ),
        format!(
            "- prompt_candidate_tool_counts: `{}`",
            c.candidate_tools.python_repr()
        ),
        format!("- skill_source_counts: `{}`", c.skill_sources.python_repr()),
        format!(
            "- human_feedback_label_counts: `{}`",
            c.feedback_labels.python_repr()
        ),
        format!(
            "- human_feedback_target_counts: `{}`",
            c.feedback_targets.python_repr()
        ),
        format!(
            "- human_feedback_action_counts: `{}`",
            c.feedback_actions.python_repr()
        ),
        format!(
            "- hook_failure_target_counts: `{}`",
            c.failure_targets.python_repr()
        ),
        format!("- hook_quality_counts: `{}`", c.quality.python_repr()),
    ]
}

fn named_section(name: &str, lines: Vec<String>) -> Vec<String> {
    let mut output = vec![format!("## {name}"), String::new()];
    output.extend(lines);
    output.push(String::new());
    output
}

fn render_guide(evidence: &Evidence, observation: Option<&[String]>) -> String {
    let mut lines = vec![
        "# Agent Improvement Guide".into(), String::new(), "<!--".into(), "@dependency-start".into(),
        "responsibility Records generated AgentCanon improvement guidance.".into(),
        "upstream implementation tools/runtime/dispatch/agent-canon/src/agent_runtime_dashboard.rs generates this report".into(),
        "@dependency-end".into(), "-->".into(), String::new(),
        "This generated guide reports observations from the scanned inputs.".into(),
        "It does not establish a repair scope or authorize changes.".into(), String::new(),
        "## Evidence Summary".into(), String::new(),
    ];
    lines.extend(evidence_summary_lines(evidence));
    lines.push(String::new());
    if let Some(observation) = observation {
        lines.extend(named_section(
            "Selected Completed Run Observation",
            observation.to_vec(),
        ));
    }
    let mut guidance = Vec::new();
    if !evidence.issue_refs.is_empty() || evidence.pending_issue_packet_count > 0 {
        guidance.push("- Use linked Issues to confirm the current owner and authorized scope; their presence does not make resolving every Issue part of this task.".to_owned());
    }
    if !evidence.counts.failures.0.is_empty() {
        guidance.push("- Inspect repeated hook failure fingerprints to locate the concrete cause before choosing an in-scope repair.".to_owned());
    }
    if !evidence.counts.failure_targets.0.is_empty() {
        guidance.push("- Observed Failure Targets are affected inputs, not established cause locations; trace the failing operation to its responsible code.".to_owned());
    }
    if !evidence.counts.checker_targets.0.is_empty() {
        guidance.push("- Inspect repeated checker targets against the selected contract; decide whether the tool, skill, or target code owns the cause.".to_owned());
    }
    if !evidence.counts.quality.0.is_empty() {
        guidance.push("- Treat missing or historical fields as observability limits until the producing contract establishes that those fields were required.".to_owned());
    }
    if guidance.is_empty() {
        guidance.push("- No failing hook evidence was found in the scanned inputs.".into());
    }
    lines.extend(named_section("Improvement Guidance", guidance));
    for (name, counter) in [
        ("Skill Usage Evidence", &evidence.counts.skills),
        ("Prompt Candidate Skills", &evidence.counts.candidate_skills),
        (
            "Prompt Candidate Workflows",
            &evidence.counts.candidate_workflows,
        ),
        ("Prompt Candidate Tools", &evidence.counts.candidate_tools),
        ("Skill Event Coverage", &evidence.counts.skill_events),
        ("Skill Source Fields", &evidence.counts.skill_sources),
        ("Human Feedback Labels", &evidence.counts.feedback_labels),
        ("Human Feedback Targets", &evidence.counts.feedback_targets),
        ("Human Feedback Actions", &evidence.counts.feedback_actions),
        ("Hook Runtime Namespaces", &evidence.counts.namespaces),
        ("Hook Tool Evidence", &evidence.counts.tools),
        ("Code Checker Targets", &evidence.counts.checker_targets),
        ("Observed Failure Targets", &evidence.counts.failure_targets),
        ("Hook Observability Counters", &evidence.counts.quality),
    ] {
        lines.extend(named_section(name, counter.markdown(MAX_COUNTER_LINES)));
    }
    lines.extend(named_section(
        "GitHub Issues",
        evidence
            .issue_refs
            .iter()
            .map(|value| format!("- {value}"))
            .collect::<Vec<_>>()
            .into_iter()
            .chain(if evidence.issue_refs.is_empty() {
                vec![format!(
                    "- No repository-qualified Issue URL in the scanned private packets; {} valid pending packet(s) have no Issue number.",
                    evidence.unnumbered_pending_issue_packet_count
                )]
            } else {
                Vec::new()
            })
            .collect(),
    ));
    lines.extend(named_section(
        "Repeated Hook Failures",
        evidence.counts.failures.markdown(MAX_FAILURE_LINES),
    ));
    let knowledge = evidence
        .knowledge_entries
        .iter()
        .map(|(path, count)| format!("- `{path}`: `{count}`"))
        .collect();
    lines.extend(named_section("Private Knowledge Entry Counts", knowledge));
    lines.join("\n")
}

fn is_recent(path: &Path, epoch: Option<i64>) -> bool {
    epoch.is_none_or(|cutoff| {
        path.metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .is_some_and(|time| time.as_secs() as i64 >= cutoff)
    })
}

fn runtime_boundary(
    root: &Path,
    runtime_root: Option<&Path>,
) -> Result<RuntimeArtifactBoundary, String> {
    RuntimeArtifactBoundary::for_source(root, runtime_root, true)
}

fn run_guide(options: Options) -> Result<PathBuf, String> {
    let source_root =
        fs::canonicalize(&options.root).map_err(|error| format!("resolve source root: {error}"))?;
    let boundary = runtime_boundary(&source_root, options.runtime_root.as_deref())?;
    let evidence = collect_evidence(&source_root, Some(boundary.root()), None)?;
    let observation = options
        .observation
        .as_deref()
        .map(|path| {
            let bytes = boundary
                .read_bytes(path)?
                .ok_or_else(|| format!("selected observation is missing: {}", path.display()))?;
            if bytes.len() > crate::prompt_revision_candidates::MAX_OBSERVATION_BYTES {
                return Err(format!(
                    "selected observation exceeds {} bytes",
                    crate::prompt_revision_candidates::MAX_OBSERVATION_BYTES
                ));
            }
            let value = serde_json::from_slice(&bytes)
                .map_err(|error| format!("selected observation is invalid JSON: {error}"))?;
            crate::prompt_revision_candidates::render_selected_observation(
                &value,
                &evidence.records,
                &known_skill_ids(&evidence.root),
            )
        })
        .transpose()?;
    boundary.atomic_write_text(
        &options.output,
        &render_guide(&evidence, observation.as_deref()),
        options.output_mode,
    )
}

/// Run the read-only improvement-guide command.
pub fn run_guide_cli(args: &[String]) -> i32 {
    match parse_options(args).and_then(run_guide) {
        Ok(path) => {
            println!("AGENT_IMPROVEMENT_GUIDE={}", path.display());
            0
        }
        Err(error) if error.is_empty() => {
            println!("usage: agent-canon {GUIDE_SELECTOR} [--root ROOT] [--runtime-root ROOT] [--observation PATH] [--out PATH] [--output-mode 600|644]");
            0
        }
        Err(error) => {
            eprintln!("agent-canon {GUIDE_SELECTOR}: {error}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        add_hook_entry, pending_issue_packets, project_oat_diagnosis, Counter, EvidenceCounts,
        ISSUE_PACKET_DIR,
    };
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::Path;

    #[test]
    fn counter_retains_first_seen_order_and_most_common_ties() {
        let mut counter = Counter::default();
        counter.add("z");
        counter.add("a");
        counter.add("z");
        assert_eq!(counter.sorted(), vec![("z", 2), ("a", 1)]);
    }

    #[test]
    fn requested_skill_is_selection_evidence_but_not_observed_usage() {
        let entry = json!({
            "hook_run_id": "requested-only",
            "hook_log_namespace": "test",
            "event": "UserPromptSubmit",
            "status": "pass",
            "skills": [],
            "selected_skills": ["code-cleanup"],
            "skill_selection_kind": "requested_skill",
            "skill_observation_status": "unknown",
            "candidate_skills": ["dependency-analysis"],
            "skill_source_fields": ["prompt"],
            "observed_text_field_count": 1
        });
        let path = Path::new("skill_usage.jsonl");
        let mut counts = EvidenceCounts::default();
        let mut reset_epochs = BTreeMap::new();
        let known_skills =
            BTreeSet::from(["code-cleanup".to_owned(), "dependency-analysis".to_owned()]);
        let root = Path::new(".");
        add_hook_entry(
            &mut counts,
            path,
            &entry,
            &known_skills,
            &mut reset_epochs,
            root,
        );

        assert_eq!(counts.skills.total(), 0);
        assert_eq!(counts.candidate_skills.get("dependency-analysis"), 1);
        assert_eq!(counts.quality.get("skill_usage_unobserved"), 1);
    }

    #[test]
    fn oat_dashboard_projection_keeps_selected_locators_and_omits_trace_text() {
        let projected = project_oat_diagnosis(json!({
            "schema": "agent_canon.oat_diagnosis.v1",
            "diagnostic_id": "diag-1",
            "created_at": "2026-12-17T00:00:00Z",
            "status": "partial",
            "mode": "detection",
            "trace_text": "must not enter dashboard projection",
            "upstream": {"repository":"deeplearning-wisc/OAT","revision":"7aeefc14c7eacb53560b154fbf7e7ac112e980d2"},
            "model": {"revision":"model-v1"},
            "calibration": {"revision":"calibration-v1"},
            "coverage_summary":{"target_runs":1,"complete_target_runs":0,"partial_target_runs":1,"original_steps":2,"scored_steps":1,"unknown_steps":1,"step_coverage":0.5},
            "normal_detection_summary":{
                "oat":{"complete_normal_runs":0,"normal_runs_with_candidates":0,"normal_run_false_alarm_rate":null,"scored_normal_steps":0,"selected_normal_steps":0,"normal_step_false_positive_rate":null},
                "status_rule":{"complete_normal_runs":0,"normal_runs_with_candidates":0,"normal_run_false_alarm_rate":null,"scored_normal_steps":0,"selected_normal_steps":0,"normal_step_false_positive_rate":null},
                "simple_representation":{"complete_normal_runs":0,"normal_runs_with_candidates":0,"normal_run_false_alarm_rate":null,"scored_normal_steps":0,"selected_normal_steps":0,"normal_step_false_positive_rate":null},
                "llm_review":{"status":"not_run_offline"}
            },
            "failure_attribution_summary":{
                "oat":{"status":"unavailable","annotated_failure_runs":0,"evaluated_failure_runs":0},
                "status_rule":{"status":"unavailable","annotated_failure_runs":0,"evaluated_failure_runs":0},
                "simple_representation":{"status":"unavailable","annotated_failure_runs":0,"evaluated_failure_runs":0},
                "llm_review":{"status":"not_run_offline"}
            },
            "baselines":{
                "status_rule":{"method":"visible_tool_event_error_status","threshold":0.5},
                "simple_representation":{"method":"train_success_centroid_l2","revision":"centroid-v1","threshold":1.0,"fallback_min_detections":0},
                "llm_review":{"status":"not_run_offline"}
            },
            "targets": [{
                "run_id":"run-1","outcome":"success","rubric_id":"rubric-v1",
                "outcome_locator":"rubric/result","coverage":"partial",
                "original_step_count":2,"scored_step_count":1,"selected_step_count":1,
                "unknown_step_ids":["step-b"],
                "unknown_steps":[{"step_id":"step-b","reason":"input_unobservable","evidence_locator":"trace/steps/1"}],
                "evaluation":{"status":"incomplete_coverage"},
                "baseline_evaluation":{"status_rule":{"status":"incomplete_coverage"},"simple_representation":{"status":"incomplete_coverage"}},
                "baselines":{
                    "status_rule":{"steps":[{"step_id":"step-a","score":0.0,"threshold":0.5,"selected":false,"status":"scored"},{"step_id":"step-b","status":"unknown","selected":false}]},
                    "simple_representation":{"steps":[{"step_id":"step-a","score":0.5,"threshold":1.0,"selected":false,"status":"scored"},{"step_id":"step-b","status":"unknown","selected":false}]}
                },
                "steps":[
                    {"step_id":"step-a","score":2.0,"threshold":1.0,"selected":true,"evidence_locator":"trace/steps/0"},
                    {"step_id":"step-b","status":"unknown","selected":false,"evidence_locator":"trace/steps/1"}
                ]
            }]
        }))
        .expect("valid OAT artifact projection");
        assert_eq!(projected["targets"][0]["coverage"], "partial");
        assert_eq!(
            projected["targets"][0]["unknown_step_ids"],
            json!(["step-b"])
        );
        assert_eq!(
            projected["targets"][0]["unknown_steps"][0]["reason"],
            "input_unobservable"
        );
        assert_eq!(
            projected["targets"][0]["selected_steps"][0]["step_id"],
            "step-a"
        );
        assert_eq!(
            projected["targets"][0]["selected_steps"][0]["evidence_locator"],
            "trace/steps/0"
        );
        assert_eq!(
            projected["targets"][0]["evaluation"]["status"],
            "incomplete_coverage"
        );
        assert_eq!(projected["coverage_summary"]["step_coverage"], 0.5);
        assert_eq!(
            projected["baselines"]["llm_review"]["status"],
            "not_run_offline"
        );
        assert_eq!(
            projected["normal_detection_summary"]["oat"]["complete_normal_runs"],
            0
        );
        assert_eq!(
            projected["failure_attribution_summary"]["oat"]["status"],
            "unavailable"
        );
        assert!(projected.get("trace_text").is_none());
        assert!(projected["targets"][0].get("steps").is_none());
    }

    #[test]
    fn pending_issue_inventory_counts_valid_unnumbered_packets_without_private_text() {
        let temp = tempfile::tempdir().expect("temporary pending packet root");
        let pending = temp.path().join(ISSUE_PACKET_DIR).join("pending");
        fs::create_dir_all(&pending).unwrap();
        let body_digest = format!("sha256:{}", "a".repeat(64));
        fs::write(
            pending.join("unnumbered.json"),
            serde_json::to_vec(&json!({
                "schema":"agent-canon.feedback.issue-packet.v1",
                "status":"pending",
                "repository":"owner/repo",
                "title":"Private title must not be copied",
                "body_locator":"/private/body.md",
                "body_digest":body_digest
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            pending.join("numbered.json"),
            serde_json::to_vec(&json!({
                "schema":"agent-canon.feedback.issue-packet.v1",
                "status":"pending",
                "repository":"owner/repo",
                "number":"42",
                "body_locator":"/private/other-body.md",
                "body_digest":format!("sha256:{}", "b".repeat(64))
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            pending.join("resolved.json"),
            serde_json::to_vec(&json!({
                "schema":"agent-canon.feedback.issue-packet.v1",
                "status":"synced",
                "repository":"owner/repo",
                "body_locator":"/private/resolved.md",
                "body_digest":format!("sha256:{}", "c".repeat(64))
            }))
            .unwrap(),
        )
        .unwrap();

        let result = pending_issue_packets([temp.path().to_path_buf()]);
        assert_eq!(result.packet_count, 2);
        assert_eq!(result.unnumbered_count, 1);
        assert_eq!(
            result.issue_refs,
            vec!["https://github.com/owner/repo/issues/42"]
        );
    }
}
