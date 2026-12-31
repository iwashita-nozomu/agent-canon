// @dependency-start
// contract implementation
// responsibility Owns source-linked private wiki revisions, conflict checks, stale-source linting, and history reads.
// upstream design ../../../../../../documents/runtime/private-feedback-knowledge.md defines the private wiki contract.
// upstream implementation ../private_feedback.rs owns source records, the spool lock, and private sync requests.
// downstream implementation ../../../../../../tests/agent_tools/test_private_feedback.py verifies wiki behavior.
// @dependency-end

use super::{
    active_source_records, candidate_body, collect_source_records, sha256_hex, emit, fail, log_root,
    read_record_bytes, sensitive, source_relation_ref, storage, text, topic_slug,
    validate_source_relation, write_error, Args, Result, SourceIdentity, Store, SCHEMA,
};
use crate::private_feedback_records::SourceRecord;
use crate::runtime_boundary::RuntimeDirectory;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

const WIKI_SCHEMA: &str = "agent-canon.private-wiki-page.v1";
const WIKI_PAGE_LIMIT: usize = 128 * 1024;
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct WikiDraft {
    schema: String,
    title: String,
    scope: String,
    claims: Vec<WikiClaim>,
    #[serde(default)]
    related_pages: Vec<String>,
    #[serde(default)]
    open_questions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct WikiClaim {
    id: String,
    text: String,
    sources: Vec<WikiCitation>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct WikiCitation {
    locator: String,
    content_digest: String,
    span: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
struct WikiSourceIdentity {
    locator: String,
    content_digest: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct StoredWikiPage {
    schema: String,
    page: String,
    revision: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    authorized_sources: Vec<WikiSourceIdentity>,
    parent_revision: Option<String>,
    created_at: String,
    content: WikiDraft,
}

#[derive(Serialize)]
struct WikiRevisionIdentity<'a> {
    parent_revision: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    authorized_sources: Vec<WikiSourceIdentity>,
    content: &'a WikiDraft,
}

#[derive(Serialize)]
struct WikiRevisionCommit<'a> {
    schema: &'a str,
    page: &'a str,
    revision: &'a str,
    created_at: &'a str,
}

fn wiki_now() -> Result<String> {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|_| fail("clock_failed", "UTC timestamp unavailable"))
}

#[cfg(feature = "private-content-search")]
pub(super) fn collect_content_sources(store: &Store, log: &Path) -> Result<Vec<SourceRecord>> {
    let sources = active_source_records(collect_source_records(store, log)?)?;
    let pages = collect_wiki_pages(store, log)?;
    let page_ids = pages
        .iter()
        .map(|(page, _, _)| page.page.as_str())
        .collect::<BTreeSet<_>>();
    let mut stale_pages = BTreeSet::new();
    for (page, _, _) in &pages {
        let (stale_sources, unauthorized_sources, missing_pages) =
            wiki_staleness(page, &sources, &page_ids);
        if !stale_sources.is_empty()
            || !unauthorized_sources.is_empty()
            || !missing_pages.is_empty()
        {
            stale_pages.insert(page.page.clone());
        }
    }
    loop {
        let mut newly_stale = Vec::new();
        for (page, _, _) in &pages {
            if stale_pages.contains(&page.page) {
                continue;
            }
            if page
                .content
                .related_pages
                .iter()
                .any(|related| stale_pages.contains(related))
            {
                newly_stale.push(page.page.clone());
            }
        }
        if newly_stale.is_empty() {
            break;
        }
        stale_pages.extend(newly_stale);
    }
    let mut sources = sources;
    for (page, bytes, storage) in pages {
        if stale_pages.contains(&page.page) {
            continue;
        }
        let locator = wiki_current_locator(&page.page);
        sources.push(SourceRecord {
            locator,
            content_digest: format!("sha256:{}", sha256_hex(&bytes)),
            bytes,
            storage,
            source_revision: BTreeSet::from([page.revision]),
            source_time: BTreeSet::from([page.created_at]),
        });
    }
    Ok(sources)
}

fn wiki_current_locator(page: &str) -> String {
    format!("knowledge/wiki/{page}/current.json")
}

fn wiki_revision_locator(page: &str, revision: &str) -> String {
    format!("knowledge/wiki/{page}/revisions/{revision}.json")
}

fn wiki_revision_marker_locator(page: &str, revision: &str) -> String {
    let revision = revision.strip_prefix("sha256:").unwrap_or(revision);
    format!("knowledge/wiki/{page}/events/{revision}.json")
}

fn wiki_revision(
    draft: &WikiDraft,
    parent_revision: Option<&str>,
    authorized_sources: &[WikiSourceIdentity],
) -> Result<String> {
    let bytes = serde_json::to_vec(&WikiRevisionIdentity {
        parent_revision,
        authorized_sources: authorized_sources.to_vec(),
        content: draft,
    })
    .map_err(|_| {
        fail(
            "serialization_failed",
            "private wiki page serialization failed",
        )
    })?;
    Ok(format!("sha256:{}", sha256_hex(&bytes)))
}

fn validate_wiki_page(page: &StoredWikiPage, expected_slug: &str) -> Result<()> {
    if page.schema != WIKI_SCHEMA
        || page.page != expected_slug
        || page.content.schema != WIKI_SCHEMA
        || page.revision
            != wiki_revision(
                &page.content,
                page.parent_revision.as_deref(),
                &page.authorized_sources,
            )?
        || OffsetDateTime::parse(&page.created_at, &Rfc3339).is_err()
    {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki page integrity check failed",
        ));
    }
    Ok(())
}

fn parse_wiki_page(bytes: &[u8], expected_slug: &str) -> Result<StoredWikiPage> {
    let page: StoredWikiPage = serde_json::from_slice(bytes)
        .map_err(|_| fail("wiki_page_invalid", "private wiki page JSON is invalid"))?;
    validate_wiki_page(&page, expected_slug)?;
    Ok(page)
}

fn wiki_current_bytes(
    store: &Store,
    log: &Path,
    page: &str,
) -> Result<Option<(Vec<u8>, BTreeSet<String>)>> {
    let path = PathBuf::from(wiki_current_locator(page));
    let pending = store.spool.read_candidate(&path).map_err(storage)?;
    let archived = match RuntimeDirectory::open(log, false) {
        Ok(root) => root.read_candidate(&path).map_err(storage)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(storage(error)),
    };
    match (pending, archived) {
        (Some(pending), Some(archived)) if pending == archived => Ok(Some((
            pending,
            BTreeSet::from(["pending".to_owned(), "archived".to_owned()]),
        ))),
        (Some(pending), Some(_)) | (Some(pending), None) => {
            Ok(Some((pending, BTreeSet::from(["pending".to_owned()]))))
        }
        (None, Some(archived)) => Ok(Some((archived, BTreeSet::from(["archived".to_owned()])))),
        (None, None) => Ok(None),
    }
}

fn wiki_names(root: &RuntimeDirectory) -> Result<BTreeSet<String>> {
    let mut pages = BTreeSet::new();
    for path in root.files(Path::new("knowledge/wiki")).map_err(storage)? {
        let components = path.components().collect::<Vec<_>>();
        if let [Component::Normal(knowledge), Component::Normal(wiki), Component::Normal(page), Component::Normal(file)] =
            components.as_slice()
        {
            if knowledge.to_str() == Some("knowledge")
                && wiki.to_str() == Some("wiki")
                && file.to_str() == Some("current.json")
            {
                pages.insert(page.to_string_lossy().into_owned());
            }
        }
    }
    Ok(pages)
}

type WikiSnapshot = (StoredWikiPage, Vec<u8>, BTreeSet<String>);

fn collect_wiki_pages(store: &Store, log: &Path) -> Result<Vec<WikiSnapshot>> {
    let mut names = wiki_names(&store.spool)?;
    match RuntimeDirectory::open(log, false) {
        Ok(root) => names.extend(wiki_names(&root)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(storage(error)),
    }
    let mut pages = Vec::new();
    for name in names {
        let slug = topic_slug(&name)?;
        if slug != name {
            return Err(fail(
                "wiki_page_invalid",
                "private wiki page locator is invalid",
            ));
        }
        let Some((bytes, storage)) = wiki_current_bytes(store, log, &slug)? else {
            continue;
        };
        let page = parse_wiki_page(&bytes, &slug)?;
        let revision = page.revision.strip_prefix("sha256:").ok_or_else(|| {
            fail(
                "wiki_page_invalid",
                "private wiki revision identifier is invalid",
            )
        })?;
        if revision.len() != 64 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(fail(
                "wiki_page_invalid",
                "private wiki revision identifier is invalid",
            ));
        }
        let path = PathBuf::from(wiki_revision_locator(&slug, revision));
        let (revision_bytes, _) = read_record_bytes(&store.spool, log, &path)?;
        if revision_bytes != bytes {
            return Err(fail(
                "wiki_page_invalid",
                "private wiki revision snapshot differs",
            ));
        }
        pages.push((page, bytes, storage));
    }
    Ok(pages)
}

fn wiki_staleness(
    page: &StoredWikiPage,
    sources: &[SourceRecord],
    pages: &BTreeSet<&str>,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let source_map = sources
        .iter()
        .map(|source| {
            (
                SourceIdentity {
                    locator: source.locator.clone(),
                    content_digest: source.content_digest.clone(),
                },
                source,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut stale_sources = BTreeSet::new();
    let allowed = page
        .authorized_sources
        .iter()
        .map(|source| SourceIdentity {
            locator: source.locator.clone(),
            content_digest: source.content_digest.clone(),
        })
        .collect::<BTreeSet<_>>();
    let mut unauthorized_sources = BTreeSet::new();
    for citation in page.content.claims.iter().flat_map(|claim| &claim.sources) {
        let key = SourceIdentity {
            locator: citation.locator.clone(),
            content_digest: citation.content_digest.to_ascii_lowercase(),
        };
        if !allowed.contains(&key) {
            unauthorized_sources
                .insert(format!("{}={}", citation.locator, citation.content_digest));
            continue;
        }
        let Some(source) = source_map.get(&key) else {
            stale_sources.insert(format!("{}={}", citation.locator, citation.content_digest));
            continue;
        };
        let source_text = String::from_utf8_lossy(&source.bytes);
        let body = candidate_body(&source_text).unwrap_or(&source_text);
        if citation.span.trim().is_empty() || !body.contains(&citation.span) {
            stale_sources.insert(format!("{}={}", citation.locator, citation.content_digest));
        }
    }
    let missing_pages = page
        .content
        .related_pages
        .iter()
        .filter(|related| !pages.contains(related.as_str()))
        .cloned()
        .collect::<BTreeSet<_>>();
    (
        stale_sources.into_iter().collect(),
        unauthorized_sources.into_iter().collect(),
        missing_pages.into_iter().collect(),
    )
}

fn validate_authorized_sources(
    requested: &[String],
    store: &Store,
    log: &Path,
    sources: &[SourceRecord],
) -> Result<Vec<WikiSourceIdentity>> {
    if requested.is_empty() || requested.len() > 512 {
        return Err(fail(
            "wiki_scope_required",
            "wiki revision requires a bounded explicit source allowlist",
        ));
    }
    let current = sources
        .iter()
        .map(|source| SourceIdentity {
            locator: source.locator.clone(),
            content_digest: source.content_digest.clone(),
        })
        .collect::<BTreeSet<_>>();
    let mut allowed = BTreeSet::new();
    for reference in requested {
        let canonical = validate_source_relation(reference, &store.spool, log)?;
        let (_, locator, content_digest) = source_relation_ref(&canonical)?;
        let key = SourceIdentity {
            locator: locator.clone(),
            content_digest: content_digest.clone(),
        };
        if !current.contains(&key) {
            return Err(fail(
                "wiki_source_not_current",
                "allowlisted source is superseded or retracted",
            ));
        }
        allowed.insert(WikiSourceIdentity {
            locator,
            content_digest,
        });
    }
    Ok(allowed.into_iter().collect())
}

fn validate_wiki_draft(
    draft: &WikiDraft,
    page: &str,
    authorized_sources: &[WikiSourceIdentity],
    sources: &[SourceRecord],
) -> Result<()> {
    let serialized = serde_json::to_vec(draft)
        .map_err(|_| fail("wiki_page_invalid", "private wiki page JSON is invalid"))?;
    if serialized.len() > WIKI_PAGE_LIMIT
        || sensitive(std::str::from_utf8(&serialized).unwrap_or_default())
        || draft.schema != WIKI_SCHEMA
        || draft.title.trim().is_empty()
        || draft.scope.trim().is_empty()
        || draft.claims.is_empty()
        || draft.claims.len() > 512
        || draft.related_pages.len() > 128
        || draft.open_questions.len() > 128
    {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki page violates its content bounds",
        ));
    }
    let mut claim_ids = BTreeSet::new();
    let source_map = sources
        .iter()
        .map(|source| {
            (
                SourceIdentity {
                    locator: source.locator.clone(),
                    content_digest: source.content_digest.clone(),
                },
                source,
            )
        })
        .collect::<BTreeMap<_, _>>();
    let allowed = authorized_sources
        .iter()
        .map(|source| SourceIdentity {
            locator: source.locator.clone(),
            content_digest: source.content_digest.clone(),
        })
        .collect::<BTreeSet<_>>();
    if allowed.is_empty() {
        return Err(fail(
            "wiki_scope_required",
            "wiki revision requires at least one authorized source",
        ));
    }
    let mut cited = BTreeSet::new();
    let mut citation_count = 0;
    for claim in &draft.claims {
        if claim.id.trim().is_empty()
            || claim.text.trim().is_empty()
            || !claim_ids.insert(claim.id.as_str())
            || claim.sources.is_empty()
        {
            return Err(fail(
                "wiki_claim_invalid",
                "each private wiki claim needs a unique id and source",
            ));
        }
        for citation in &claim.sources {
            citation_count += 1;
            let (_, locator, content_digest) =
                source_relation_ref(&format!("{}={}", citation.locator, citation.content_digest))?;
            let identity = SourceIdentity {
                locator,
                content_digest,
            };
            if !allowed.contains(&identity) {
                return Err(fail(
                    "wiki_source_not_allowed",
                    "wiki citation is outside the selected source allowlist",
                ));
            }
            let Some(source) = source_map.get(&identity) else {
                return Err(fail(
                    "wiki_source_stale",
                    "wiki citation does not name a current source",
                ));
            };
            let body = text(source.bytes.clone())?;
            let body = candidate_body(&body)?;
            if citation.span.trim().is_empty() || !body.contains(&citation.span) {
                return Err(fail(
                    "wiki_source_span_missing",
                    "wiki citation span is not present in its source",
                ));
            }
            cited.insert(identity);
        }
    }
    if citation_count > 2048 {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki page has too many citations",
        ));
    }
    if cited != allowed {
        return Err(fail(
            "wiki_scope_has_unused_source",
            "every selected source must support at least one cited claim",
        ));
    }
    let mut related = BTreeSet::new();
    for link in &draft.related_pages {
        let slug = topic_slug(link)?;
        if slug != *link || slug == page || !related.insert(link.as_str()) {
            return Err(fail(
                "wiki_page_invalid",
                "private wiki related-page link is invalid",
            ));
        }
    }
    if draft
        .open_questions
        .iter()
        .any(|question| question.trim().is_empty())
    {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki open question is empty",
        ));
    }
    Ok(())
}

fn wiki_revision_path(page: &str, revision: &str) -> Result<PathBuf> {
    let revision = revision.strip_prefix("sha256:").unwrap_or(revision);
    if revision.len() != 64 || !revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(fail(
            "wiki_revision_invalid",
            "wiki revision must be a sha256 digest",
        ));
    }
    Ok(PathBuf::from(wiki_revision_locator(page, revision)))
}

fn wiki_revision_marker_bytes(page: &StoredWikiPage) -> Result<Vec<u8>> {
    serde_json::to_vec(&WikiRevisionCommit {
        schema: WIKI_SCHEMA,
        page: &page.page,
        revision: &page.revision,
        created_at: &page.created_at,
    })
    .map_err(|_| {
        fail(
            "serialization_failed",
            "private wiki commit marker serialization failed",
        )
    })
}

fn wiki_revision_committed(store: &Store, log: &Path, page: &StoredWikiPage) -> Result<bool> {
    let path = PathBuf::from(wiki_revision_marker_locator(&page.page, &page.revision));
    let expected = wiki_revision_marker_bytes(page)?;
    match read_record_bytes(&store.spool, log, &path) {
        Ok((actual, _)) if actual == expected => Ok(true),
        Ok(_) => Err(fail("wiki_page_invalid", "wiki commit marker is invalid")),
        Err(error) if error.code == "knowledge_not_found" => Ok(false),
        Err(error) => Err(error),
    }
}

fn verify_wiki_snapshot(
    store: &Store,
    log: &Path,
    page: &StoredWikiPage,
    current_bytes: &[u8],
) -> Result<()> {
    validate_wiki_page(page, &page.page)?;
    let revision_path = wiki_revision_path(&page.page, &page.revision)?;
    let (revision_bytes, _) = read_record_bytes(&store.spool, log, &revision_path)?;
    if revision_bytes != current_bytes {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki revision snapshot differs",
        ));
    }
    Ok(())
}

fn wiki_revise(args: &Args) -> Result<()> {
    let page_slug = topic_slug(&args.topic)?;
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .map_err(|_| fail("wiki_page_invalid", "private wiki input must be UTF-8 JSON"))?;
    if input.len() > WIKI_PAGE_LIMIT || sensitive(&input) {
        return Err(fail(
            "private_data_rejected",
            "private wiki page exceeds its content boundary",
        ));
    }
    let draft: WikiDraft = serde_json::from_str(&input)
        .map_err(|_| fail("wiki_page_invalid", "private wiki page JSON is invalid"))?;
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let sources = active_source_records(collect_source_records(&store, &log)?)?;
        let authorized_sources =
            validate_authorized_sources(&args.allow_sources, &store, &log, &sources)?;
        validate_wiki_draft(&draft, &page_slug, &authorized_sources, &sources)?;
        let path = PathBuf::from(wiki_current_locator(&page_slug));
        let current = wiki_current_bytes(&store, &log, &page_slug)?;
        let previous_page = match current.as_ref() {
            Some((bytes, _)) => {
                let stored = parse_wiki_page(bytes, &page_slug)?;
                verify_wiki_snapshot(&store, &log, &stored, bytes)?;
                match args.base_revision.as_deref() {
                    Some(base) if base == stored.revision => {}
                    Some(_) => {
                        return Err(fail(
                            "wiki_revision_conflict",
                            "wiki page changed since the supplied base revision",
                        ));
                    }
                    None
                        if stored.content == draft
                            && stored.authorized_sources == authorized_sources => {}
                    None => {
                        return Err(fail(
                            "wiki_base_revision_required",
                            "revising an existing page requires --base-revision",
                        ));
                    }
                }
                Some(stored)
            }
            None if args.base_revision.is_some() => {
                return Err(fail(
                    "wiki_revision_conflict",
                    "base revision was supplied for a page that does not exist",
                ));
            }
            None => None,
        };
        let unchanged = previous_page
            .as_ref()
            .is_some_and(|previous| {
                previous.content == draft && previous.authorized_sources == authorized_sources
            });
        let parent_revision = if unchanged {
            previous_page
                .as_ref()
                .and_then(|previous| previous.parent_revision.clone())
        } else {
            previous_page
                .as_ref()
                .map(|previous| previous.revision.clone())
        };
        let revision = if unchanged {
            previous_page
                .as_ref()
                .map(|previous| previous.revision.clone())
                .ok_or_else(|| fail("wiki_page_invalid", "unchanged page has no prior revision"))?
        } else {
            wiki_revision(&draft, parent_revision.as_deref(), &authorized_sources)?
        };
        let state = if unchanged {
            "unchanged"
        } else if previous_page.is_some() {
            "updated"
        } else {
            "created"
        };
        let revision_path = wiki_revision_path(&page_slug, &revision)?;
        let created_at = if unchanged {
            previous_page
                .as_ref()
                .map(|previous| previous.created_at.clone())
                .ok_or_else(|| fail("wiki_page_invalid", "unchanged page has no creation time"))?
        } else {
            match read_record_bytes(&store.spool, &log, &revision_path) {
            Ok((bytes, _)) => {
                let old = parse_wiki_page(&bytes, &page_slug)?;
                if old.revision != revision
                    || old.parent_revision != parent_revision
                    || old.authorized_sources != authorized_sources
                    || old.content != draft
                {
                    return Err(fail(
                        "wiki_revision_conflict",
                        "content-addressed wiki revision has different content",
                    ));
                }
                old.created_at
            }
            Err(error) if error.code == "knowledge_not_found" => wiki_now()?,
            Err(error) => return Err(error),
            }
        };
        let stored = StoredWikiPage {
            schema: WIKI_SCHEMA.to_owned(),
            page: page_slug.clone(),
            revision: revision.clone(),
            authorized_sources,
            parent_revision,
            created_at,
            content: draft,
        };
        let bytes = serde_json::to_vec_pretty(&stored)
            .map_err(|_| fail("serialization_failed", "private wiki page serialization failed"))?;
        store
            .spool
            .write_once(&revision_path, &bytes)
            .map_err(write_error)?;
        if state != "unchanged" {
            store
                .spool
                .atomic_write_bytes(&path, &bytes, 0o600)
                .map_err(storage)?;
        }
        let marker_path = PathBuf::from(wiki_revision_marker_locator(&page_slug, &revision));
        let marker_created = if wiki_revision_committed(&store, &log, &stored)? {
            false
        } else {
            let marker_bytes = wiki_revision_marker_bytes(&stored)?;
            store
                .spool
                .write_once(&marker_path, &marker_bytes)
                .map_err(write_error)?;
            true
        };
        let request_reused = if state == "unchanged" && !marker_created {
            true
        } else {
            store.sync_request()?
        };
        emit(&json!({
            "schema": SCHEMA,
            "status": state,
            "page": page_slug,
            "locator": path.to_string_lossy().replace('\\', "/"),
            "revision": revision,
            "created_at": stored.created_at,
            "claim_count": stored.content.claims.len(),
            "authorized_source_count": stored.authorized_sources.len(),
            "source_count": stored.content.claims.iter().map(|claim| claim.sources.len()).sum::<usize>(),
            "sync_request": if request_reused { "reused" } else { "created" },
        }))
    })
}

fn wiki_revisions(
    store: &Store,
    log: &Path,
    page: &str,
) -> Result<Vec<(StoredWikiPage, Vec<u8>, String)>> {
    let directory = PathBuf::from(format!("knowledge/wiki/{page}/revisions"));
    let mut revisions = BTreeSet::new();
    let mut collect = |root: &RuntimeDirectory| -> Result<()> {
        for path in root.files(&directory).map_err(storage)? {
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
                if stem.len() == 64 && stem.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    revisions.insert(stem.to_owned());
                }
            }
        }
        Ok(())
    };
    collect(&store.spool)?;
    match RuntimeDirectory::open(log, false) {
        Ok(root) => collect(&root)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(storage(error)),
    }
    let current_revision = match wiki_current_bytes(store, log, page)? {
        Some((bytes, _)) => {
            let current = parse_wiki_page(&bytes, page)?;
            let revision = current
                .revision
                .strip_prefix("sha256:")
                .ok_or_else(|| fail("wiki_page_invalid", "wiki revision identifier is invalid"))?
                .to_owned();
            revisions.insert(revision.clone());
            Some(revision)
        }
        None => None,
    };
    let mut pages = Vec::new();
    for revision in revisions {
        let path = wiki_revision_path(page, &revision)?;
        let (bytes, storage) = read_record_bytes(&store.spool, log, &path)?;
        let stored = parse_wiki_page(&bytes, page)?;
        if stored.revision != format!("sha256:{revision}") {
            return Err(fail(
                "wiki_page_invalid",
                "wiki revision locator does not match content",
            ));
        }
        let committed = if current_revision.as_deref() == Some(revision.as_str()) {
            true
        } else {
            wiki_revision_committed(store, log, &stored)?
        };
        if !committed {
            continue;
        }
        pages.push((stored, bytes, storage.to_owned()));
    }
    Ok(pages)
}

fn wiki_read(args: &Args) -> Result<()> {
    let page_slug = topic_slug(&args.topic)?;
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let (bytes, storage, historical) = if let Some(revision) = args.revision.as_deref() {
            let revision_path = wiki_revision_path(&page_slug, revision)?;
            let (bytes, storage) = read_record_bytes(&store.spool, &log, &revision_path)?;
            let page = parse_wiki_page(&bytes, &page_slug)?;
            let current = wiki_current_bytes(&store, &log, &page_slug)?
                .map(|(bytes, _)| parse_wiki_page(&bytes, &page_slug))
                .transpose()?;
            let is_current = current.is_some_and(|current| current.revision == page.revision);
            if !is_current && !wiki_revision_committed(&store, &log, &page)? {
                return Err(fail(
                    "wiki_revision_pending",
                    "wiki revision snapshot has no completed commit marker",
                ));
            }
            let historical = !is_current;
            (bytes, storage.to_owned(), historical)
        } else if let Some(as_of) = args.as_of.as_deref() {
            let cutoff = OffsetDateTime::parse(as_of, &Rfc3339)
                .map_err(|_| fail("wiki_time_invalid", "--as-of must be an RFC3339 timestamp"))?;
            let selected = wiki_revisions(&store, &log, &page_slug)?
                .into_iter()
                .filter_map(|(page, bytes, storage)| {
                    let created_at = OffsetDateTime::parse(&page.created_at, &Rfc3339).ok()?;
                    (created_at <= cutoff).then_some((page, bytes, storage, created_at))
                })
                .max_by_key(|(_, _, _, created_at)| *created_at)
                .ok_or_else(|| fail("wiki_revision_not_found", "no wiki revision existed at that time"))?;
            let current = wiki_current_bytes(&store, &log, &page_slug)?
                .map(|(bytes, _)| parse_wiki_page(&bytes, &page_slug))
                .transpose()?;
            (
                selected.1,
                selected.2,
                current.is_none_or(|current| current.revision != selected.0.revision),
            )
        } else {
            let (bytes, storage) = wiki_current_bytes(&store, &log, &page_slug)?.ok_or_else(|| {
                fail("wiki_page_not_found", "private wiki page is unavailable")
            })?;
            (bytes, storage.into_iter().collect::<Vec<_>>().join(","), false)
        };
        let stored = parse_wiki_page(&bytes, &page_slug)?;
        verify_wiki_snapshot(&store, &log, &stored, &bytes)?;
        let sources = active_source_records(collect_source_records(&store, &log)?)?;
        let pages = collect_wiki_pages(&store, &log)?;
        let page_ids = pages.iter().map(|(page, _, _)| page.page.as_str()).collect();
        let (stale_sources, unauthorized_sources, missing_pages) =
            wiki_staleness(&stored, &sources, &page_ids);
        let mut output = json!({
            "schema": SCHEMA,
            "status": if stale_sources.is_empty() && unauthorized_sources.is_empty() && missing_pages.is_empty() { "current" } else { "stale" },
            "page": stored.page,
            "locator": if historical { wiki_revision_locator(&page_slug, stored.revision.trim_start_matches("sha256:")) } else { wiki_current_locator(&page_slug) },
            "revision": stored.revision,
            "created_at": stored.created_at,
            "authorized_source_count": stored.authorized_sources.len(),
            "historical": historical,
            "storage": storage,
            "stale_sources": stale_sources,
            "unauthorized_sources": unauthorized_sources,
            "missing_pages": missing_pages,
        });
        if args.show {
            output["content"] = serde_json::to_value(&stored.content)
                .map_err(|_| fail("serialization_failed", "private wiki page serialization failed"))?;
        }
        emit(&output)
    })
}

fn wiki_lint(args: &Args) -> Result<()> {
    let selected = if args.topic.trim().is_empty() {
        None
    } else {
        Some(topic_slug(&args.topic)?)
    };
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let sources = active_source_records(collect_source_records(&store, &log)?)?;
        let pages = collect_wiki_pages(&store, &log)?;
        let page_ids = pages.iter().map(|(page, _, _)| page.page.as_str()).collect();
        if selected
            .as_deref()
            .is_some_and(|selected| !pages.iter().any(|(page, _, _)| page.page == selected))
        {
            return Err(fail("wiki_page_not_found", "private wiki page is unavailable"));
        }
        let mut stale_pages = BTreeSet::new();
        let mut details = BTreeMap::new();
        for (page, _, storage) in &pages {
            let (stale_sources, unauthorized_sources, missing_pages) =
                wiki_staleness(page, &sources, &page_ids);
            if !stale_sources.is_empty()
                || !unauthorized_sources.is_empty()
                || !missing_pages.is_empty()
            {
                stale_pages.insert(page.page.clone());
            }
            details.insert(
                page.page.clone(),
                json!({
                    "page": page.page,
                    "revision": page.revision,
                    "created_at": page.created_at,
                    "authorized_source_count": page.authorized_sources.len(),
                    "storage": storage,
                    "status": if stale_sources.is_empty() && unauthorized_sources.is_empty() && missing_pages.is_empty() { "current" } else { "stale" },
                    "stale_sources": stale_sources,
                    "unauthorized_sources": unauthorized_sources,
                    "missing_pages": missing_pages,
                }),
            );
        }
        loop {
            let mut changed = false;
            for (page, _, _) in &pages {
                if stale_pages.contains(&page.page) {
                    continue;
                }
                if page.content.related_pages.iter().any(|related| stale_pages.contains(related)) {
                    stale_pages.insert(page.page.clone());
                    if let Some(detail) = details.get_mut(&page.page) {
                        detail["status"] = json!("stale");
                        detail["stale_related_pages"] = json!(page.content.related_pages.iter().filter(|related| stale_pages.contains(*related)).collect::<Vec<_>>());
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        if let Some(selected) = selected.as_deref() {
            details.retain(|page, _| page == selected);
        }
        let stale_count = details
            .values()
            .filter(|detail| detail["status"].as_str() == Some("stale"))
            .count();
        emit(&json!({
            "schema": SCHEMA,
            "status": if stale_count == 0 { "current" } else { "stale" },
            "checked_pages": details.len(),
            "stale_pages": stale_count,
            "pages": details.into_values().collect::<Vec<_>>(),
        }))
    })
}

pub(super) fn run(args: &Args) -> Result<()> {
    match args.wiki_action.as_str() {
        "revise" => wiki_revise(args),
        "read" => wiki_read(args),
        "lint" => wiki_lint(args),
        _ => Err(fail("usage", "wiki action must be revise, read, or lint")),
    }
}
