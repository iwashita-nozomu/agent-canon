// @dependency-start
// contract implementation
// responsibility Owns the optional rebuildable private Memvid v2 content-search provider derived from authorized feedback and knowledge records.
// upstream design ../../../../../documents/runtime/private-feedback-knowledge.md owns private storage and body-free result boundaries.
// upstream implementation private_feedback_records.rs owns provider-neutral source records.
// upstream implementation runtime_boundary.rs owns external runtime files, directory permissions, and atomic replacement.
// downstream implementation private_feedback.rs selects this backend only for explicit body search.
// downstream implementation ../../../../../tests/agent_tools/test_private_feedback.py verifies search/read behavior.
// @dependency-end
//! Local full-text search over authorized private feedback and knowledge records.

use crate::private_feedback_records::SourceRecord;
use crate::runtime_boundary::RuntimeDirectory;
use memvid_core::memvid::search::max_index_payload;
use memvid_core::types::{AclEnforcementMode, FrameStatus, VerificationStatus};
use memvid_core::{Memvid, MemvidError, PutOptions, SearchRequest};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

const INDEX_DIRECTORY: &str = "private-feedback-search";
const INDEX_FILE: &str = "private-feedback.mv2";
const STAGING_FILE: &str = ".private-feedback.stage.mv2";
const URI_PREFIX: &str = "agentcanon-private://";
const CURRENT_SCOPE: &str = "agentcanon-private://current/";
const HISTORY_SCOPE: &str = "agentcanon-private://history/";
const SEARCH_LIMIT: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IndexError {
    pub(crate) code: &'static str,
    pub(crate) detail: &'static str,
}

impl IndexError {
    fn new(code: &'static str, detail: &'static str) -> Self {
        Self { code, detail }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ContentHit {
    pub(crate) locator: String,
    pub(crate) content_digest: String,
    pub(crate) storage: Vec<String>,
    pub(crate) source_revision: String,
    pub(crate) source_time: String,
    pub(crate) rank: usize,
    pub(crate) historical: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SearchResult {
    pub(crate) hits: Vec<ContentHit>,
    pub(crate) total_hits: usize,
    pub(crate) truncated: bool,
    pub(crate) index_build_ms: u64,
    pub(crate) search_elapsed_ms: u64,
    pub(crate) index_bytes: u64,
    pub(crate) index_frames: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IndexKind {
    Current,
    History,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IndexIdentity {
    kind: IndexKind,
    locator: String,
    content_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IndexFrame {
    frame_id: u64,
    identity: IndexIdentity,
    source_revision: String,
    source_time: String,
}

pub(crate) fn search(
    runtime: &RuntimeDirectory,
    runtime_root: &Path,
    sources: &[SourceRecord],
    query: &str,
    history: bool,
) -> Result<SearchResult, IndexError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(IndexError::new(
            "query_required",
            "content search requires a non-empty query",
        ));
    }
    if sources
        .iter()
        .any(|source| format!("sha256:{}", sha256(&source.bytes)) != source.content_digest)
    {
        return Err(IndexError::new(
            "source_digest_invalid",
            "private source digest does not match its bytes",
        ));
    }
    if sources.iter().any(|source| {
        u64::try_from(source.bytes.len()).map_or(true, |size| size > max_index_payload())
    }) {
        return Err(IndexError::new(
            "content_too_large",
            "private source record exceeds the Memvid index limit",
        ));
    }
    let index_dir = runtime
        .child(Path::new(INDEX_DIRECTORY), true)
        .map_err(|_| {
            IndexError::new(
                "index_unavailable",
                "private search index directory is unavailable",
            )
        })?;
    index_dir.make_private().map_err(|_| {
        IndexError::new(
            "index_unavailable",
            "private search index directory is unavailable",
        )
    })?;
    let index_path = runtime_root.join(INDEX_DIRECTORY).join(INDEX_FILE);
    let (mut memory, index_build_ms) =
        synchronize_index(runtime, &index_dir, runtime_root, &index_path, sources)?;
    let request = SearchRequest {
        query: query.to_owned(),
        top_k: SEARCH_LIMIT,
        snippet_chars: 0,
        uri: None,
        scope: Some(if history {
            HISTORY_SCOPE.to_owned()
        } else {
            CURRENT_SCOPE.to_owned()
        }),
        cursor: None,
        as_of_frame: None,
        as_of_ts: None,
        no_sketch: true,
        acl_context: None,
        acl_enforcement_mode: AclEnforcementMode::Audit,
    };
    let response = match memory.search(request) {
        Ok(response) => response,
        Err(MemvidError::InvalidQuery { .. }) => {
            return Err(IndexError::new(
                "content_query_invalid",
                "private content query is invalid",
            ));
        }
        Err(MemvidError::LexNotEnabled)
            if !query_may_match_index(&mut memory, sources, query, history)? =>
        {
            let stats = memory.stats().map_err(|_| {
                IndexError::new(
                    "index_stats_failed",
                    "private search index stats unavailable",
                )
            })?;
            return Ok(SearchResult {
                hits: Vec::new(),
                total_hits: 0,
                truncated: false,
                index_build_ms,
                search_elapsed_ms: 0,
                index_bytes: stats.size_bytes,
                index_frames: stats.frame_count,
            });
        }
        Err(MemvidError::Lock(_) | MemvidError::Locked(_)) => {
            return Err(IndexError::new(
                "index_busy",
                "private search index is in use",
            ));
        }
        Err(_) => {
            return Err(IndexError::new(
                "content_query_failed",
                "private content query failed",
            ));
        }
    };
    let mut current_storage = BTreeMap::new();
    for source in sources {
        current_storage.insert(
            (source.locator.clone(), source.content_digest.clone()),
            source.storage.iter().cloned().collect::<Vec<_>>(),
        );
    }
    let mut seen = BTreeSet::new();
    let hits = response
        .hits
        .iter()
        .filter_map(|hit| {
            let identity = parse_uri(&hit.uri)?;
            if (history && identity.kind != IndexKind::History)
                || (!history && identity.kind != IndexKind::Current)
                || !seen.insert((identity.locator.clone(), identity.content_digest.clone()))
            {
                return None;
            }
            let storage = if identity.kind == IndexKind::History {
                vec!["history".to_owned()]
            } else {
                current_storage
                    .get(&(identity.locator.clone(), identity.content_digest.clone()))
                    .cloned()
                    .unwrap_or_default()
            };
            Some(ContentHit {
                locator: identity.locator,
                content_digest: identity.content_digest,
                storage,
                source_revision: hit
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.extra_metadata.get("source_revision"))
                    .cloned()
                    .unwrap_or_else(|| "unavailable".to_owned()),
                source_time: hit
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.extra_metadata.get("source_time"))
                    .cloned()
                    .unwrap_or_else(|| "unavailable".to_owned()),
                rank: hit.rank,
                historical: identity.kind == IndexKind::History,
            })
        })
        .collect::<Vec<_>>();
    let stats = memory.stats().map_err(|_| {
        IndexError::new(
            "index_stats_failed",
            "private search index stats unavailable",
        )
    })?;
    Ok(SearchResult {
        hits,
        total_hits: response.total_hits,
        truncated: response.total_hits > response.hits.len(),
        index_build_ms,
        search_elapsed_ms: u64::try_from(response.elapsed_ms).unwrap_or(u64::MAX),
        index_bytes: stats.size_bytes,
        index_frames: stats.frame_count,
    })
}

fn elapsed_ms(elapsed: std::time::Duration) -> u64 {
    u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
}

fn query_may_match_index(
    memory: &mut Memvid,
    sources: &[SourceRecord],
    query: &str,
    history: bool,
) -> Result<bool, IndexError> {
    let terms = query
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|term| !term.is_empty())
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return Ok(true);
    }
    if history {
        for frame in index_frames(memory)? {
            if frame.identity.kind != IndexKind::History {
                continue;
            }
            let content = memory
                .frame_text_by_id(frame.frame_id)
                .map_err(|_| {
                    IndexError::new(
                        "index_read_failed",
                        "private history frame could not be read",
                    )
                })?
                .to_lowercase();
            if terms.iter().any(|term| content.contains(term)) {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    Ok(sources.iter().any(|source| {
        let content = String::from_utf8_lossy(&source.bytes).to_lowercase();
        terms.iter().any(|term| content.contains(term))
    }))
}

fn memvid_error(error: MemvidError) -> IndexError {
    match error {
        MemvidError::Locked(_) | MemvidError::Lock(_) => {
            IndexError::new("index_busy", "private search index is in use")
        }
        MemvidError::Io { .. } => {
            IndexError::new("index_unavailable", "private search index is unavailable")
        }
        _ => IndexError::new("index_invalid", "private search index is invalid"),
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(value: &str) -> Option<Vec<u8>> {
    if value.len() % 2 != 0 {
        return None;
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_nibble(pair[0])?;
            let low = hex_nibble(pair[1])?;
            Some(high * 16 + low)
        })
        .collect()
}

fn hex_nibble(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

fn uri(kind: IndexKind, locator: &str, content_digest: &str) -> String {
    let kind = match kind {
        IndexKind::Current => "current",
        IndexKind::History => "history",
    };
    let digest = content_digest
        .strip_prefix("sha256:")
        .unwrap_or(content_digest);
    format!("{URI_PREFIX}{kind}/{}/{digest}", hex(locator.as_bytes()))
}

fn parse_uri(uri: &str) -> Option<IndexIdentity> {
    let suffix = uri.strip_prefix(URI_PREFIX)?;
    let (kind, suffix) = suffix.split_once('/')?;
    let kind = match kind {
        "current" => IndexKind::Current,
        "history" => IndexKind::History,
        _ => return None,
    };
    let (locator, digest_and_chunk) = suffix.split_once('/')?;
    let digest = if let Some((digest, chunk)) = digest_and_chunk.split_once('#') {
        let page = chunk.strip_prefix("page-")?;
        if page.is_empty() || !page.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        digest
    } else {
        digest_and_chunk
    };
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let locator = String::from_utf8(unhex(locator)?).ok()?;
    Some(IndexIdentity {
        kind,
        locator,
        content_digest: format!("sha256:{digest}"),
    })
}

fn put_options(kind: IndexKind, source: &SourceRecord) -> PutOptions {
    let version = match kind {
        IndexKind::Current => "current",
        IndexKind::History => "history",
    };
    PutOptions::builder()
        .uri(uri(kind, &source.locator, &source.content_digest))
        .title(&source.locator)
        .tag("source_locator", &source.locator)
        .tag("source_digest", &source.content_digest)
        .tag("index_version", version)
        .tag(
            "storage",
            source.storage.iter().cloned().collect::<Vec<_>>().join(","),
        )
        .tag("source_revision", metadata_values(&source.source_revision))
        .tag("source_time", metadata_values(&source.source_time))
        .auto_tag(false)
        .extract_triplets(false)
        .extract_dates(false)
        .enable_embedding(false)
        .instant_index(false)
        .extraction_budget_ms(0)
        .build()
}

fn metadata_values(values: &BTreeSet<String>) -> String {
    if values.is_empty() {
        "unavailable".to_owned()
    } else {
        values.iter().cloned().collect::<Vec<_>>().join(",")
    }
}

fn history_options(
    locator: &str,
    content_digest: &str,
    source_revision: &str,
    source_time: &str,
) -> PutOptions {
    let source = SourceRecord {
        locator: locator.to_owned(),
        content_digest: content_digest.to_owned(),
        bytes: Vec::new(),
        storage: BTreeSet::from(["history".to_owned()]),
        source_revision: BTreeSet::from([source_revision.to_owned()]),
        source_time: BTreeSet::from([source_time.to_owned()]),
    };
    put_options(IndexKind::History, &source)
}

fn index_frames(memory: &Memvid) -> Result<Vec<IndexFrame>, IndexError> {
    let mut frames = Vec::new();
    for index in 0..memory.frame_count() {
        let frame_id = u64::try_from(index)
            .map_err(|_| IndexError::new("index_invalid", "index frame identity is invalid"))?;
        let frame = memory
            .frame_by_id(frame_id)
            .map_err(|_| IndexError::new("index_invalid", "index frame cannot be read"))?;
        if frame.status != FrameStatus::Active {
            continue;
        }
        let Some(uri) = frame.uri.as_deref() else {
            continue;
        };
        if let Some(identity) = parse_uri(uri) {
            frames.push(IndexFrame {
                frame_id,
                identity,
                source_revision: frame
                    .extra_metadata
                    .get("source_revision")
                    .cloned()
                    .unwrap_or_else(|| "unavailable".to_owned()),
                source_time: frame
                    .extra_metadata
                    .get("source_time")
                    .cloned()
                    .unwrap_or_else(|| "unavailable".to_owned()),
            });
        } else if uri.starts_with(URI_PREFIX) {
            return Err(IndexError::new(
                "index_invalid",
                "private index URI is invalid",
            ));
        }
    }
    Ok(frames)
}

fn reconcile_index(memory: &mut Memvid, sources: &[SourceRecord]) -> Result<bool, IndexError> {
    let frames = index_frames(memory)?;
    let mut current = BTreeMap::<String, IndexFrame>::new();
    let mut historical = BTreeSet::<(String, String)>::new();
    for frame in frames {
        match frame.identity.kind {
            IndexKind::Current => {
                if current
                    .insert(frame.identity.locator.clone(), frame)
                    .is_some()
                {
                    return Err(IndexError::new(
                        "index_invalid",
                        "duplicate current source frame",
                    ));
                }
            }
            IndexKind::History => {
                historical.insert((frame.identity.locator, frame.identity.content_digest));
            }
        }
    }
    let desired = sources
        .iter()
        .map(|source| (source.locator.as_str(), source.content_digest.as_str()))
        .collect::<BTreeSet<_>>();
    let stale = current
        .iter()
        .filter(|(locator, frame)| {
            !desired.contains(&(locator.as_str(), frame.identity.content_digest.as_str()))
        })
        .map(|(locator, frame)| (locator.clone(), frame.clone()))
        .collect::<Vec<_>>();
    let mut changed = false;
    for (locator, frame) in stale {
        let key = (locator.clone(), frame.identity.content_digest.clone());
        if historical.contains(&key) {
            memory.delete_frame(frame.frame_id).map_err(|_| {
                IndexError::new("index_update_failed", "stale frame could not be removed")
            })?;
        } else {
            memory
                .update_frame(
                    frame.frame_id,
                    None,
                    history_options(
                        &locator,
                        &frame.identity.content_digest,
                        &frame.source_revision,
                        &frame.source_time,
                    ),
                    None,
                )
                .map_err(|_| {
                    IndexError::new("index_update_failed", "stale frame could not be archived")
                })?;
            historical.insert(key);
        }
        changed = true;
    }
    for source in sources {
        let Some(frame) = current.get(&source.locator) else {
            continue;
        };
        if frame.identity.content_digest != source.content_digest {
            continue;
        }
        let source_revision = metadata_values(&source.source_revision);
        let source_time = metadata_values(&source.source_time);
        if frame.source_revision == source_revision && frame.source_time == source_time {
            continue;
        }
        memory
            .update_frame(
                frame.frame_id,
                Some(source.bytes.clone()),
                put_options(IndexKind::Current, source),
                None,
            )
            .map_err(|_| {
                IndexError::new(
                    "index_update_failed",
                    "source revision metadata could not be refreshed",
                )
            })?;
        changed = true;
    }
    for source in sources {
        let current_matches = current
            .get(&source.locator)
            .is_some_and(|frame| frame.identity.content_digest == source.content_digest);
        if !current_matches {
            memory
                .put_bytes_with_options(&source.bytes, put_options(IndexKind::Current, source))
                .map_err(|_| {
                    IndexError::new("index_update_failed", "source record could not be indexed")
                })?;
            changed = true;
        }
    }
    Ok(changed)
}

fn verify_index(path: &Path) -> Result<(), IndexError> {
    let report = Memvid::verify(path, false).map_err(|_| {
        IndexError::new(
            "index_verify_failed",
            "private search index verification failed",
        )
    })?;
    if report.overall_status == VerificationStatus::Failed {
        return Err(IndexError::new(
            "index_verify_failed",
            "private search index verification failed",
        ));
    }
    let reopened = Memvid::open(path).map_err(|_| {
        IndexError::new(
            "index_unavailable",
            "private search index could not be reopened",
        )
    })?;
    let stats = reopened.stats().map_err(|_| {
        IndexError::new(
            "index_stats_failed",
            "private search index stats unavailable",
        )
    })?;
    if !stats.has_lex_index {
        return Err(IndexError::new(
            "index_verify_failed",
            "private search index has no lexical index",
        ));
    }
    Ok(())
}

fn rebuild_index(
    runtime: &RuntimeDirectory,
    index_dir: &RuntimeDirectory,
    runtime_root: &Path,
    sources: &[SourceRecord],
) -> Result<(), IndexError> {
    let stage_path = runtime_root.join(INDEX_DIRECTORY).join(STAGING_FILE);
    let _ = index_dir.remove_file(Path::new(STAGING_FILE));
    let result = (|| {
        let mut memory = Memvid::create(&stage_path).map_err(|_| {
            IndexError::new(
                "index_rebuild_failed",
                "private search index rebuild failed",
            )
        })?;
        for source in sources {
            memory
                .put_bytes_with_options(&source.bytes, put_options(IndexKind::Current, source))
                .map_err(|_| {
                    IndexError::new(
                        "index_rebuild_failed",
                        "private source record could not be indexed",
                    )
                })?;
        }
        memory.commit().map_err(|_| {
            IndexError::new("index_commit_failed", "private search index commit failed")
        })?;
        drop(memory);
        verify_index(&stage_path)?;
        let bytes = index_dir
            .read_candidate(Path::new(STAGING_FILE))
            .map_err(|_| {
                IndexError::new(
                    "index_rebuild_failed",
                    "private staging index could not be read",
                )
            })?
            .ok_or_else(|| {
                IndexError::new("index_rebuild_failed", "private staging index is missing")
            })?;
        runtime
            .atomic_write_bytes(&Path::new(INDEX_DIRECTORY).join(INDEX_FILE), &bytes, 0o600)
            .map_err(|_| {
                IndexError::new(
                    "index_publish_failed",
                    "private search index could not be published",
                )
            })?;
        verify_index(&runtime_root.join(INDEX_DIRECTORY).join(INDEX_FILE))?;
        Ok(())
    })();
    let cleanup = index_dir.remove_file(Path::new(STAGING_FILE));
    match (result, cleanup) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) if error.kind() != std::io::ErrorKind::NotFound => {
            Err(IndexError::new(
                "index_cleanup_failed",
                "private staging index cleanup failed",
            ))
        }
        (Ok(()), _) => Ok(()),
    }
}

fn is_lock_error(error: &MemvidError) -> bool {
    matches!(error, MemvidError::Locked(_) | MemvidError::Lock(_))
}

fn is_missing_index(error: &MemvidError) -> bool {
    matches!(error, MemvidError::Io { source, .. } if source.kind() == std::io::ErrorKind::NotFound)
}

fn is_corrupt_index(error: &MemvidError) -> bool {
    match error {
        MemvidError::Io { source, .. } => matches!(
            source.kind(),
            std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::InvalidData
        ),
        MemvidError::Decode(_)
        | MemvidError::ChecksumMismatch { .. }
        | MemvidError::InvalidHeader { .. }
        | MemvidError::InvalidToc { .. }
        | MemvidError::WalCorruption { .. }
        | MemvidError::InvalidTimeIndex { .. } => true,
        _ => false,
    }
}

fn synchronize_index(
    runtime: &RuntimeDirectory,
    index_dir: &RuntimeDirectory,
    runtime_root: &Path,
    index_path: &Path,
    sources: &[SourceRecord],
) -> Result<(Memvid, u64), IndexError> {
    let start = Instant::now();
    let mut memory = match Memvid::open(index_path) {
        Ok(memory) => memory,
        Err(error) if is_missing_index(&error) || is_corrupt_index(&error) => {
            rebuild_index(runtime, index_dir, runtime_root, sources)?;
            let memory = Memvid::open(index_path).map_err(memvid_error)?;
            return Ok((memory, elapsed_ms(start.elapsed())));
        }
        Err(error) if is_lock_error(&error) => {
            return Err(IndexError::new(
                "index_busy",
                "private search index is in use",
            ));
        }
        Err(error) => return Err(memvid_error(error)),
    };
    let stats = memory.stats().map_err(|_| {
        IndexError::new(
            "index_stats_failed",
            "private search index stats unavailable",
        )
    })?;
    if !stats.has_lex_index {
        drop(memory);
        rebuild_index(runtime, index_dir, runtime_root, sources)?;
        let memory = Memvid::open(index_path).map_err(memvid_error)?;
        return Ok((memory, elapsed_ms(start.elapsed())));
    }
    if !stats.lex_enabled {
        memory.enable_lex().map_err(|_| {
            IndexError::new(
                "index_lex_enable_failed",
                "private lexical index could not be enabled",
            )
        })?;
        memory.commit().map_err(|_| {
            IndexError::new("index_commit_failed", "private search index commit failed")
        })?;
    }
    let changed = match reconcile_index(&mut memory, sources) {
        Ok(changed) => changed,
        Err(_) => {
            drop(memory);
            let start = Instant::now();
            rebuild_index(runtime, index_dir, runtime_root, sources)?;
            let memory = Memvid::open(index_path).map_err(memvid_error)?;
            return Ok((memory, elapsed_ms(start.elapsed())));
        }
    };
    if changed {
        if memory.commit().is_err() {
            drop(memory);
            let start = Instant::now();
            rebuild_index(runtime, index_dir, runtime_root, sources)?;
            let memory = Memvid::open(index_path).map_err(memvid_error)?;
            return Ok((memory, elapsed_ms(start.elapsed())));
        }
        drop(memory);
        if verify_index(index_path).is_err() {
            let start = Instant::now();
            rebuild_index(runtime, index_dir, runtime_root, sources)?;
            let memory = Memvid::open(index_path).map_err(|_| {
                IndexError::new(
                    "index_unavailable",
                    "private search index could not be reopened",
                )
            })?;
            return Ok((memory, elapsed_ms(start.elapsed())));
        }
        memory = Memvid::open(index_path).map_err(memvid_error)?;
    }
    Ok((memory, elapsed_ms(start.elapsed())))
}
