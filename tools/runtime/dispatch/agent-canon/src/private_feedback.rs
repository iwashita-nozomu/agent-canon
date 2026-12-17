// @dependency-start
// contract implementation
// responsibility Owns native private feedback/knowledge storage and body-free receipts.
// upstream design ../../../../../documents/runtime/private-feedback-knowledge.md command and storage contract
// upstream implementation runtime_boundary.rs owns handle-relative runtime files and locks
// downstream implementation private_feedback/wiki.rs owns source-linked wiki revision lifecycle
// downstream implementation private_feedback_records.rs owns provider-neutral source records
// downstream implementation private_feedback_index.rs owns optional local content search
// downstream implementation ../../../../../tests/agent_tools/test_private_feedback.py verifies public behavior
// @dependency-end

#[cfg(feature = "private-content-search")]
use crate::private_feedback_index;
use crate::private_feedback_records::SourceRecord;
use crate::runtime_boundary::RuntimeDirectory;
use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
#[cfg(feature = "private-content-search")]
use std::time::Instant;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

mod wiki;

const SCHEMA: &str = "agent-canon.private-feedback.v1";
const REQUEST_SCHEMA: &str = "agent-canon.private-feedback-sync-request.v1";
const REQUEST: &str = "sync-request.json";
const LOCK: &str = "spool/.private-feedback.lock";
const CAPTURE_LIMIT: usize = 16 * 1024;
type Metadata = BTreeMap<String, String>;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SourceIdentity {
    locator: String,
    content_digest: String,
}

#[derive(Debug)]
struct Failure {
    code: &'static str,
    detail: &'static str,
}
type Result<T> = std::result::Result<T, Failure>;

fn fail(code: &'static str, detail: &'static str) -> Failure {
    Failure { code, detail }
}

fn storage(_: io::Error) -> Failure {
    fail("storage_failed", "private storage operation failed")
}

fn write_error(error: io::Error) -> Failure {
    if error.kind() == io::ErrorKind::AlreadyExists {
        fail("content_conflict", "existing private record differs")
    } else {
        storage(error)
    }
}

#[derive(Default)]
struct Args {
    runtime: Option<String>,
    log: Option<String>,
    run: String,
    task: String,
    family: String,
    operation: String,
    wiki_action: String,
    topic: String,
    text: Vec<String>,
    stdin: bool,
    show: bool,
    structured: bool,
    query: String,
    content_search: bool,
    compare_search: bool,
    history_search: bool,
    base_revision: Option<String>,
    allow_sources: Vec<String>,
    revision: Option<String>,
    as_of: Option<String>,
    supersedes: Vec<String>,
    retracts: Vec<String>,
}

fn looks_like_option(value: &str) -> bool {
    static NEGATIVE_NUMBER: OnceLock<Regex> = OnceLock::new();
    value.starts_with('-')
        && value != "-"
        && !NEGATIVE_NUMBER
            .get_or_init(|| {
                Regex::new(r"^-\d+$|^-\d*\.\d+$")
                    .expect("static argparse negative-number expression")
            })
            .is_match(value)
}

fn option_value(raw: &[String], index: usize) -> Result<String> {
    let value = raw
        .get(index + 1)
        .filter(|value| !looks_like_option(value))
        .ok_or_else(|| fail("usage", "option value required"))?;
    Ok(value.clone())
}

/// Like the inventory parser, help is an ordered parse result, not a raw scan.
fn parse(raw: &[String]) -> Result<Option<Args>> {
    let mut args = Args::default();
    let mut rest = Vec::new();
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == "--" {
            rest.extend(raw[index..].iter().cloned());
            break;
        }
        let destination = match raw[index].as_str() {
            "--runtime-root" => Some(0),
            "--log-root" => Some(1),
            "--run" => Some(2),
            "--task" => Some(3),
            _ => None,
        };
        if let Some(destination) = destination {
            let value = option_value(raw, index)?;
            match destination {
                0 => args.runtime = Some(value),
                1 => args.log = Some(value),
                2 => args.run = value,
                _ => args.task = value,
            }
            index += 2;
        } else {
            rest.push(raw[index].clone());
            index += 1;
        }
    }
    args.family = rest
        .first()
        .ok_or_else(|| fail("usage", "family required"))?
        .clone();
    if matches!(args.family.as_str(), "-h" | "--help") {
        return Ok(None);
    }
    let knowledge = matches!(args.family.as_str(), "knowledge" | "k");
    if !knowledge && !matches!(args.family.as_str(), "feedback" | "f") {
        return Err(fail("usage", "unknown private feedback family"));
    }
    // argparse defers unknown options, but an invalid command choice is immediate.
    let mut unknown = false;
    index = 1;
    while index < rest.len() {
        if matches!(rest[index].as_str(), "-h" | "--help") {
            return Ok(None);
        }
        if looks_like_option(&rest[index]) {
            if rest[index] == "--" {
                return Err(fail("usage", "operation required before literal arguments"));
            }
            unknown = true;
            index += 1;
        } else {
            args.operation = rest[index].clone();
            index += 1;
            break;
        }
    }
    if !(matches!(
        args.operation.as_str(),
        "add" | "capture" | "status" | "sync"
    ) || knowledge && matches!(args.operation.as_str(), "read" | "search" | "use" | "wiki"))
    {
        return Err(fail("usage", "unknown private feedback operation"));
    }
    let mut literal = false;
    let mut topic_present = false;
    while index < rest.len() {
        let value = &rest[index];
        if !literal {
            match value.as_str() {
                "-h" | "--help" => return Ok(None),
                "--" => {
                    literal = true;
                    index += 1;
                    continue;
                }
                "--stdin"
                    if matches!(args.operation.as_str(), "add" | "capture")
                        || args.operation == "wiki" && args.wiki_action == "revise" =>
                {
                    args.stdin = true;
                    index += 1;
                    continue;
                }
                "--show"
                    if args.operation == "read"
                        || args.operation == "wiki" && args.wiki_action == "read" =>
                {
                    args.show = true;
                    index += 1;
                    continue;
                }
                "--structured-log" if args.operation == "capture" => {
                    args.structured = true;
                    index += 1;
                    continue;
                }
                "--query" if args.operation == "search" => {
                    args.query = option_value(&rest, index)?;
                    index += 2;
                    continue;
                }
                "--content" if args.operation == "search" => {
                    args.content_search = true;
                    index += 1;
                    continue;
                }
                "--compare" if args.operation == "search" => {
                    args.compare_search = true;
                    index += 1;
                    continue;
                }
                "--history" if args.operation == "search" => {
                    args.history_search = true;
                    index += 1;
                    continue;
                }
                "--base-revision" if args.operation == "wiki" && args.wiki_action == "revise" => {
                    args.base_revision = Some(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                "--allow-source" if args.operation == "wiki" && args.wiki_action == "revise" => {
                    args.allow_sources.push(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                "--revision" if args.operation == "wiki" && args.wiki_action == "read" => {
                    args.revision = Some(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                "--as-of" if args.operation == "wiki" && args.wiki_action == "read" => {
                    args.as_of = Some(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                "--supersedes" if args.operation == "add" => {
                    args.supersedes.push(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                "--retracts" if args.operation == "add" => {
                    args.retracts.push(option_value(&rest, index)?);
                    index += 2;
                    continue;
                }
                _ if looks_like_option(value) => {
                    unknown = true;
                    index += 1;
                    continue;
                }
                _ => {}
            }
        }
        if args.operation == "wiki" && args.wiki_action.is_empty() {
            args.wiki_action = value.clone();
        } else if !topic_present
            && matches!(args.operation.as_str(), "add" | "read" | "use" | "wiki")
        {
            args.topic = value.clone();
            topic_present = true;
        } else if matches!(args.operation.as_str(), "add" | "capture") {
            args.text.push(value.clone());
        } else {
            unknown = true;
        }
        index += 1;
    }
    if matches!(args.operation.as_str(), "add" | "read" | "use") && !topic_present {
        return Err(fail("usage", "topic required"));
    }
    if args.operation == "wiki" && !matches!(args.wiki_action.as_str(), "revise" | "read" | "lint")
    {
        return Err(fail("usage", "wiki action must be revise, read, or lint"));
    }
    if args.operation == "wiki"
        && matches!(args.wiki_action.as_str(), "revise" | "read")
        && !topic_present
    {
        return Err(fail("usage", "wiki page required"));
    }
    if unknown {
        return Err(fail("usage", "unsupported private feedback argument"));
    }
    if args.structured && (!args.stdin || !args.text.is_empty()) {
        return Err(fail(
            "input_required",
            "structured capture requires --stdin",
        ));
    }
    if args.history_search && !args.content_search {
        return Err(fail(
            "usage",
            "--history requires the explicit --content search backend",
        ));
    }
    if args.content_search && args.query.trim().is_empty() {
        return Err(fail(
            "query_required",
            "content search requires --query with non-empty text",
        ));
    }
    if args.compare_search && args.query.trim().is_empty() {
        return Err(fail(
            "query_required",
            "search comparison requires --query with non-empty text",
        ));
    }
    if args.compare_search && (args.content_search || args.history_search) {
        return Err(fail(
            "usage",
            "--compare cannot be combined with --content or --history",
        ));
    }
    if args.operation == "wiki" && args.wiki_action == "revise" && !args.stdin {
        return Err(fail("input_required", "wiki revise requires --stdin JSON"));
    }
    if args.operation == "wiki" && args.wiki_action == "revise" && args.allow_sources.is_empty() {
        return Err(fail(
            "wiki_scope_required",
            "wiki revise requires an explicit --allow-source locator=digest list",
        ));
    }
    if args.revision.is_some() && args.as_of.is_some() {
        return Err(fail(
            "usage",
            "wiki read accepts only one of --revision or --as-of",
        ));
    }
    if let Some(value) = args.as_of.as_deref() {
        OffsetDateTime::parse(value, &Rfc3339)
            .map_err(|_| fail("wiki_time_invalid", "--as-of must be an RFC3339 timestamp"))?;
    }
    if (!args.supersedes.is_empty() || !args.retracts.is_empty())
        && (args.operation != "add" || !args.stdin)
    {
        return Err(fail("usage", "source relations require k/f add --stdin"));
    }
    Ok(Some(args))
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn topic_slug(value: &str) -> Result<String> {
    let mut slug = String::new();
    let mut separator = false;
    for character in value.trim().to_lowercase().chars() {
        if character.is_ascii_lowercase() || character.is_ascii_digit() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.push(character);
            separator = false;
        } else {
            separator = true;
        }
    }
    if slug.is_empty() || slug.len() > 96 {
        return Err(fail(
            "topic_invalid",
            "topic must be lowercase ASCII and non-empty",
        ));
    }
    Ok(slug)
}

fn sensitive(body: &str) -> bool {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(
        r"(?is)(?:\b(?:password|passwd|secret|token|api[_ -]?key|authorization|cookie)\b\s*[:=]\s*\S+|\bBearer\s+\S+|-----BEGIN (?:OPENSSH|RSA|EC|PRIVATE) KEY-----)"
    ).expect("static private feedback redaction expression")).is_match(&body.replace(['\u{0130}', '\u{0131}'], "i"))
}

fn body(args: &Args) -> Result<(String, &'static str)> {
    if args.stdin != args.text.is_empty() {
        return Err(fail(
            "input_required",
            "provide direct prose or --stdin, exactly once",
        ));
    }
    let mut value = if args.stdin {
        let mut value = String::new();
        io::stdin()
            .read_to_string(&mut value)
            .map_err(|_| fail("body_invalid", "body must be UTF-8 text"))?;
        value
    } else {
        args.text.join(" ").trim().to_string()
    };
    if args.structured {
        if value.len() > CAPTURE_LIMIT || sensitive(&value) {
            return Err(fail(
                "private_data_rejected",
                "structured feedback is not a permitted private payload",
            ));
        }
        return Ok((format!("{}\n", value.trim()), "structured-log"));
    }
    if value.trim().is_empty() || value.contains('\0') {
        return Err(fail("body_invalid", "body must be non-empty UTF-8 text"));
    }
    if sensitive(&value) {
        return Err(fail(
            "private_data_rejected",
            "credential-shaped or private payload is not accepted",
        ));
    }
    if args.operation == "capture" {
        value = value.trim().to_string();
    }
    value.truncate(value.trim_end().len());
    value.push('\n');
    if args.operation == "capture" && value.len() > CAPTURE_LIMIT {
        return Err(fail(
            "capture_too_large",
            "structured capture exceeds 16 KiB",
        ));
    }
    // Public capture historically normalizes through the text-add operation.
    let mode = if args.stdin && args.operation != "capture" {
        "stdin"
    } else {
        "text"
    };
    Ok((value, mode))
}

fn now() -> Result<String> {
    OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .map_err(|_| fail("clock_failed", "UTC timestamp unavailable"))?
        .format(&Rfc3339)
        .map_err(|_| fail("clock_failed", "UTC timestamp unavailable"))
}

fn source_commit() -> String {
    let configured = env::var("AGENT_CANON_SOURCE_COMMIT").unwrap_or_default();
    let configured = configured.trim();
    if (40..=64).contains(&configured.len())
        && configured
            .bytes()
            .all(|value| value.is_ascii_digit() || (b'a'..=b'f').contains(&value))
    {
        return configured.to_string();
    }
    Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

fn expanded_absolute(value: &str, code: &'static str) -> Result<PathBuf> {
    let value =
        if value == "~" || value.starts_with("~/") || (cfg!(windows) && value.starts_with("~\\")) {
            #[cfg(windows)]
            let home = env::var_os("USERPROFILE").or_else(|| {
                let mut drive = env::var_os("HOMEDRIVE").unwrap_or_default();
                drive.push(env::var_os("HOMEPATH")?);
                Some(drive)
            });
            #[cfg(not(windows))]
            let home = env::var_os("HOME");
            let home = home.ok_or_else(|| fail(code, "home directory unavailable"))?;
            PathBuf::from(home).join(value.get(2..).unwrap_or(""))
        } else {
            PathBuf::from(value)
        };
    if !value.is_absolute() {
        return Err(fail(code, "configured root must be absolute"));
    }
    Ok(value)
}

fn log_root(args: &Args) -> Result<PathBuf> {
    let configured = args
        .log
        .clone()
        .filter(|value| !value.is_empty())
        .or_else(|| {
            env::var("AGENT_CANON_LOG_ROOT")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .or_else(|| {
            env::var("AGENT_CANON_CONTROL_PARENT_ROOT")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|parent| {
                    PathBuf::from(parent.trim())
                        .join("agent-canon-log")
                        .to_string_lossy()
                        .into_owned()
                })
        })
        .ok_or_else(|| {
            fail(
                "log_root_required",
                "pass --log-root or set AGENT_CANON_LOG_ROOT/AGENT_CANON_CONTROL_PARENT_ROOT",
            )
        })?;
    let path = expanded_absolute(configured.trim(), "log_root_invalid")?;
    // Preserve the configured missing-log case without creating its checkout.
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            value => normalized.push(value.as_os_str()),
        }
    }
    let mut ancestor = normalized.clone();
    let mut suffix = Vec::new();
    while !ancestor.exists() {
        let name = ancestor
            .file_name()
            .ok_or_else(|| fail("log_root_invalid", "private log root is unavailable"))?;
        suffix.push(name.to_os_string());
        ancestor.pop();
    }
    let mut resolved = std::fs::canonicalize(ancestor).map_err(storage)?;
    for name in suffix.into_iter().rev() {
        resolved.push(name);
    }
    Ok(resolved)
}

struct Store {
    #[cfg(feature = "private-content-search")]
    runtime_root: PathBuf,
    runtime: RuntimeDirectory,
    spool: RuntimeDirectory,
}
impl Store {
    fn open(args: &Args) -> Result<Self> {
        let configured = args
            .runtime
            .clone()
            .filter(|value| !value.is_empty())
            .or_else(|| {
                env::var("AGENT_CANON_RUNTIME_ROOT")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
            })
            .ok_or_else(|| {
                fail(
                    "runtime_root_required",
                    "pass --runtime-root or set AGENT_CANON_RUNTIME_ROOT",
                )
            })?;
        let path = expanded_absolute(configured.trim(), "runtime_root_invalid")?;
        let runtime = RuntimeDirectory::open(&path, true).map_err(storage)?;
        #[cfg(feature = "private-content-search")]
        let runtime_root = std::fs::canonicalize(&path).map_err(storage)?;
        let spool = runtime
            .child(Path::new("spool/private-feedback"), true)
            .map_err(storage)?;
        spool.make_private().map_err(storage)?;
        Ok(Self {
            #[cfg(feature = "private-content-search")]
            runtime_root,
            runtime,
            spool,
        })
    }

    fn locked<T>(&self, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        let lock = self.runtime.lock(Path::new(LOCK)).map_err(storage)?;
        let result = operation();
        let unlocked = lock.finish().map_err(storage);
        match result {
            Err(error) => Err(error),
            Ok(value) => {
                unlocked?;
                Ok(value)
            }
        }
    }

    fn sync_request(&self) -> Result<bool> {
        let existing = self.spool.read(Path::new(REQUEST)).map_err(|_| {
            fail(
                "sync_request_invalid",
                "private feedback sync request is invalid",
            )
        })?;
        if let Some(bytes) = existing {
            let request: Value = serde_json::from_slice(&bytes).map_err(|_| {
                fail(
                    "sync_request_invalid",
                    "private feedback sync request is invalid",
                )
            })?;
            if request.get("schema").and_then(Value::as_str) != Some(REQUEST_SCHEMA)
                || request.get("operation").and_then(Value::as_str) != Some("sync")
                || request.get("execution_plane").and_then(Value::as_str)
                    != Some("agentcanon_tool_container")
            {
                return Err(fail(
                    "sync_request_invalid",
                    "private feedback sync request schema is invalid",
                ));
            }
            return Ok(true);
        }
        let request = json!({
            "schema": REQUEST_SCHEMA, "operation": "sync",
            "execution_plane": "agentcanon_tool_container",
            "requested_at": now()?, "source_commit": source_commit()
        });
        let mut bytes = serde_json::to_vec(&request).map_err(|_| {
            fail(
                "serialization_failed",
                "private request serialization failed",
            )
        })?;
        bytes.push(b'\n');
        self.spool
            .write_once(Path::new(REQUEST), &bytes)
            .map_err(write_error)?;
        Ok(false)
    }
}

fn scope(args: &Args) -> (String, String) {
    if args.structured {
        return (args.run.clone(), args.task.clone());
    }
    let run = if args.run.is_empty() {
        env::var("AGENT_CANON_RUN_ID").unwrap_or_default()
    } else {
        args.run.clone()
    };
    let task = if args.task.is_empty() {
        env::var("AGENT_CANON_TASK_ID").unwrap_or_default()
    } else {
        args.task.clone()
    };
    (run.trim().to_string(), task.trim().to_string())
}

fn metadata(
    kind: &str,
    topic: &str,
    locator: &str,
    content_digest: &str,
    scope: (&str, &str),
    input_mode: &str,
    status: &str,
) -> Metadata {
    let (run, task) = scope;
    [
        ("schema", SCHEMA),
        ("kind", kind),
        ("topic", topic),
        ("locator", locator),
        ("content_digest", &format!("sha256:{content_digest}")),
        ("source_commit", &source_commit()),
        ("run", run),
        ("task", task),
        ("input_mode", input_mode),
        ("status", status),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_string(), value.to_string()))
    .collect()
}

fn frontmatter(meta: &Metadata, body: &str, supersedes: &[String], retracts: &[String]) -> String {
    let mut text = format!(
        "---\nkind: {}\ntopic: {}\nsource_locator: {}\nsource_digest: {}\nrun: {}\ninput_mode: {}\nstatus: {}\n",
        meta["kind"], meta["topic"], meta["locator"], meta["content_digest"], meta["run"],
        meta["input_mode"], meta["status"]
    );
    for relation in supersedes {
        text.push_str("supersedes: ");
        text.push_str(relation);
        text.push('\n');
    }
    for relation in retracts {
        text.push_str("retracts: ");
        text.push_str(relation);
        text.push('\n');
    }
    text.push_str("---\n\n");
    text.push_str(body.trim_end());
    text.push('\n');
    text
}

fn source_relation_ref(value: &str) -> Result<(PathBuf, String, String)> {
    let (locator, content_digest) = value.split_once('=').ok_or_else(|| {
        fail(
            "source_reference_invalid",
            "source reference must be locator=digest",
        )
    })?;
    let target = read_locator(locator)?.ok_or_else(|| {
        fail(
            "source_reference_invalid",
            "source reference locator is invalid",
        )
    })?;
    let canonical_locator = target.path.to_string_lossy().replace('\\', "/");
    if locator != canonical_locator {
        return Err(fail(
            "source_reference_invalid",
            "source reference locator must use canonical separators",
        ));
    }
    if !content_digest.starts_with("sha256:")
        || content_digest.len() != 71
        || !content_digest[7..]
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(fail(
            "source_reference_invalid",
            "source reference digest must be a full sha256 digest",
        ));
    }
    Ok((
        target.path,
        canonical_locator,
        content_digest.to_ascii_lowercase(),
    ))
}

fn validate_source_relation(value: &str, spool: &RuntimeDirectory, log: &Path) -> Result<String> {
    let (path, locator, content_digest) = source_relation_ref(value)?;
    let (bytes, _) = read_record_bytes(spool, log, &path)?;
    if format!("sha256:{}", digest(&bytes)) != content_digest {
        return Err(fail(
            "source_reference_stale",
            "source reference digest does not match the current record",
        ));
    }
    Ok(format!("{locator}={content_digest}"))
}

fn emit(value: &impl serde::Serialize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)
        .map_err(|_| fail("output_failed", "metadata output failed"))?;
    out.write_all(b"\n")
        .map_err(|_| fail("output_failed", "metadata output failed"))
}

fn add(args: &Args) -> Result<()> {
    let (body, mode) = body(args)?;
    let capture = args.operation == "capture";
    let kind = if !capture && matches!(args.family.as_str(), "knowledge" | "k") {
        "knowledge"
    } else {
        "feedback"
    };
    let topic = if capture {
        "runtime-feedback".to_string()
    } else {
        topic_slug(&args.topic)?
    };
    let store = Store::open(args)?;
    let (run, task) = scope(args);
    let relation_log = if args.supersedes.is_empty() && args.retracts.is_empty() {
        None
    } else {
        Some(log_root(args)?)
    };
    let hash = digest(body.as_bytes());
    let locator = if kind == "feedback" {
        format!("feedback/{topic}/{}.md", &hash[..16])
    } else {
        format!("knowledge/topics/{topic}/candidate.md")
    };
    let mut meta = metadata(
        kind,
        &topic,
        &locator,
        &hash,
        (&run, &task),
        mode,
        if kind == "feedback" {
            "observed"
        } else {
            "candidate"
        },
    );
    let reused = store.locked(|| {
        let supersedes = args
            .supersedes
            .iter()
            .map(|value| {
                relation_log
                    .as_deref()
                    .ok_or_else(|| {
                        fail(
                            "log_root_required",
                            "source relation needs private log access",
                        )
                    })
                    .and_then(|log| validate_source_relation(value, &store.spool, log))
            })
            .collect::<Result<BTreeSet<_>>>()?
            .into_iter()
            .collect::<Vec<_>>();
        let retracts = args
            .retracts
            .iter()
            .map(|value| {
                relation_log
                    .as_deref()
                    .ok_or_else(|| {
                        fail(
                            "log_root_required",
                            "source relation needs private log access",
                        )
                    })
                    .and_then(|log| validate_source_relation(value, &store.spool, log))
            })
            .collect::<Result<BTreeSet<_>>>()?
            .into_iter()
            .collect::<Vec<_>>();
        store
            .spool
            .write_once(
                Path::new(&locator),
                frontmatter(&meta, &body, &supersedes, &retracts).as_bytes(),
            )
            .map_err(write_error)?;
        store.sync_request()
    })?;
    if !args.structured {
        meta.insert("status".to_string(), "spooled".to_string());
    }
    meta.insert(
        "sync_request".to_string(),
        if reused { "reused" } else { "created" }.to_string(),
    );
    emit(&meta)
}

fn text(bytes: Vec<u8>) -> Result<String> {
    String::from_utf8(bytes).map_err(|_| fail("record_invalid", "private record is not UTF-8"))
}

fn distinct_use_scopes(contents: &str, digest: &str) -> BTreeSet<String> {
    let mut scopes = BTreeSet::new();
    let (mut run, mut task, mut candidate_digest) = (String::new(), String::new(), String::new());
    for line in contents.lines().chain(std::iter::once("## Use receipt")) {
        if let Some(value) = line.strip_prefix("candidate_digest:") {
            candidate_digest = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("run:") {
            run = value.trim().to_string();
        } else if let Some(value) = line.strip_prefix("task:") {
            task = value.trim().to_string();
        } else if line == "## Use receipt" {
            if candidate_digest == format!("sha256:{digest}") {
                if !task.is_empty() {
                    scopes.insert(format!("task:{task}"));
                } else if !run.is_empty() {
                    scopes.insert(format!("run:{run}"));
                }
            }
            (run, task, candidate_digest) = (String::new(), String::new(), String::new());
        }
    }
    scopes
}

fn skill_content(topic: &str, body: &str, hash: &str, scopes: &BTreeSet<String>) -> String {
    format!(
        "---\nkind: skill-candidate\ntopic: {topic}\nsource_locator: knowledge/topics/{topic}/candidate.md\nsource_digest: sha256:{hash}\nrun: private-feedback-promotion\ninput_mode: structured-log\nstatus: candidate\n---\n\n# {topic}\n\n{}\n\n## Evidence\n\nRepeated explicit uses in distinct task/run scopes for this source digest:\n{}\n\n## Use and limits\n\nUse only for the private runtime context represented by the source feedback.\nThis candidate is not public AgentCanon policy and is not approval or proof.\n",
        body.trim_end(), scopes.iter().map(|scope| format!("- {scope}")).collect::<Vec<_>>().join("\n")
    )
}

struct ReadLocator {
    path: PathBuf,
    kind: &'static str,
    topic: String,
    feedback: bool,
}

fn read_locator(value: &str) -> Result<Option<ReadLocator>> {
    if !value.contains('/') && !value.contains('\\') {
        return Ok(None);
    }
    let normalized = value.replace('\\', "/");
    let path = PathBuf::from(&normalized);
    if path.is_absolute()
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err(fail("locator_invalid", "private record locator is invalid"));
    }
    let components = path
        .components()
        .map(|part| part.as_os_str().to_str().unwrap_or_default())
        .collect::<Vec<_>>();
    let (kind, topic, feedback) = match components.as_slice() {
        ["knowledge", "topics", topic, "candidate.md"] => {
            ("knowledge-record-metadata", *topic, false)
        }
        ["feedback", topic, file]
            if Path::new(file).extension().and_then(|ext| ext.to_str()) == Some("md") =>
        {
            let stem = Path::new(file)
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if stem.len() != 16 || !stem.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return Err(fail(
                    "locator_invalid",
                    "private feedback locator digest is invalid",
                ));
            }
            ("feedback-record-metadata", *topic, true)
        }
        _ => {
            return Err(fail(
                "locator_invalid",
                "private record locator is outside readable records",
            ))
        }
    };
    let normalized_topic = topic_slug(topic)?;
    if normalized_topic != topic {
        return Err(fail(
            "locator_invalid",
            "private record locator is not canonical",
        ));
    }
    Ok(Some(ReadLocator {
        path,
        kind,
        topic: normalized_topic,
        feedback,
    }))
}

fn read_record_bytes(
    spool: &RuntimeDirectory,
    log: &Path,
    relative: &Path,
) -> Result<(Vec<u8>, &'static str)> {
    let pending = spool.read_candidate(relative).map_err(storage)?;
    let archived = match RuntimeDirectory::open(log, false) {
        Ok(root) => root.read_candidate(relative).map_err(storage)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(storage(error)),
    };
    match (pending, archived) {
        (Some(pending), Some(archived)) if pending == archived => Ok((pending, "pending,archived")),
        (Some(_), Some(_)) => Err(fail(
            "content_conflict",
            "private record locator has conflicting content",
        )),
        (Some(bytes), None) => Ok((bytes, "pending")),
        (None, Some(bytes)) => Ok((bytes, "archived")),
        (None, None) => Err(fail("knowledge_not_found", "private record is unavailable")),
    }
}

fn source_relations_from_bytes(bytes: &[u8], key: &str) -> Result<BTreeSet<SourceIdentity>> {
    let contents = text(bytes.to_vec())?;
    let Some(header) = contents
        .strip_prefix("---\n")
        .and_then(|value| value.split_once("\n---\n\n").map(|(header, _)| header))
    else {
        return Ok(BTreeSet::new());
    };
    let mut result = BTreeSet::new();
    for line in header.lines() {
        let Some(value) = line.strip_prefix(&format!("{key}:")) else {
            continue;
        };
        let (_, locator, content_digest) = source_relation_ref(value.trim())?;
        result.insert(SourceIdentity {
            locator,
            content_digest,
        });
    }
    Ok(result)
}

fn active_source_records(sources: Vec<SourceRecord>) -> Result<Vec<SourceRecord>> {
    let mut inactive = BTreeSet::new();
    for source in &sources {
        inactive.extend(source_relations_from_bytes(&source.bytes, "supersedes")?);
        inactive.extend(source_relations_from_bytes(&source.bytes, "retracts")?);
    }
    Ok(sources
        .into_iter()
        .filter(|source| {
            !inactive.contains(&SourceIdentity {
                locator: source.locator.clone(),
                content_digest: source.content_digest.clone(),
            })
        })
        .collect())
}

fn read(args: &Args) -> Result<()> {
    let direct = read_locator(&args.topic)?;
    let topic = if let Some(target) = direct.as_ref() {
        target.topic.clone()
    } else {
        topic_slug(&args.topic)?
    };
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let (relative, kind, direct_feedback) = match direct.as_ref() {
            Some(target) => (target.path.clone(), target.kind, target.feedback),
            None => (
                PathBuf::from(format!("knowledge/topics/{topic}/candidate.md")),
                "knowledge-record-metadata",
                false,
            ),
        };
        let (bytes, storage) = if direct.is_some() {
            read_record_bytes(&store.spool, &log, &relative)?
        } else {
            let archived = match RuntimeDirectory::open(&log, false) {
                Ok(root) => root.read_candidate(&relative).map_err(storage)?,
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => return Err(storage(error)),
            };
            (
                archived
                    .or(store.spool.read_candidate(&relative).map_err(storage)?)
                    .ok_or_else(|| {
                        fail(
                            "knowledge_not_found",
                            "private knowledge candidate is unavailable",
                        )
                    })?,
                "",
            )
        };
        let contents = text(bytes)?;
        let body = candidate_body(&contents)?;
        let hash = digest(body.as_bytes());
        if direct_feedback {
            let file_digest = relative
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            if !hash.starts_with(&file_digest.to_ascii_lowercase()) {
                return Err(fail(
                    "record_invalid",
                    "private feedback content digest does not match its locator",
                ));
            }
        }
        let (run, task) = scope(args);
        let mut meta = metadata(
            kind,
            &topic,
            &relative.to_string_lossy().replace('\\', "/"),
            &hash,
            (&run, &task),
            "read",
            "present",
        );
        if direct.is_some() {
            meta.insert("storage".to_owned(), storage.to_owned());
        }
        emit(&meta)?;
        if args.show {
            let mut output = io::stdout().lock();
            writeln!(output, "{}", body.trim_end())
                .map_err(|_| fail("output_failed", "private display failed"))?;
        }
        Ok(())
    })
}

fn candidate_body(contents: &str) -> Result<&str> {
    if contents.starts_with("---\n") {
        contents
            .split_once("\n---\n\n")
            .map(|(_, body)| body)
            .ok_or_else(|| fail("record_invalid", "private candidate metadata is invalid"))
    } else {
        Ok(contents)
    }
}

fn use_knowledge(args: &Args) -> Result<()> {
    let topic = topic_slug(&args.topic)?;
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let relative = PathBuf::from(format!("knowledge/topics/{topic}/candidate.md"));
        let archived = match RuntimeDirectory::open(&log, false) {
            Ok(root) => root.read_candidate(&relative).map_err(storage)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(storage(error)),
        };
        let bytes = archived
            .or(store.spool.read_candidate(&relative).map_err(storage)?)
            .ok_or_else(|| fail("knowledge_not_found", "private knowledge candidate is unavailable"))?;
        let contents = text(bytes)?;
        let body = candidate_body(&contents)?;
        let hash = digest(body.as_bytes());
        let (run, task) = scope(args);
        let scope_id = if !task.is_empty() {
            format!("task:{task}")
        } else if !run.is_empty() {
            format!("run:{run}")
        } else {
            return Err(fail("scope_required", "knowledge use requires a task or run scope"));
        };
        let receipt_path = PathBuf::from(format!("knowledge/topics/{topic}/use-receipt.md"));
        let archived_receipts = match RuntimeDirectory::open(&log, false) {
            Ok(root) => root.read_candidate(&receipt_path).map_err(storage)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(storage(error)),
        }
        .map(text)
        .transpose()?
        .unwrap_or_default();
        let old = text(store.spool.read(&receipt_path).map_err(storage)?.unwrap_or_default())?;
        let all_receipts = format!("{archived_receipts}\n{old}");
        let scopes = distinct_use_scopes(&all_receipts, &hash);
        let duplicate = scopes.contains(&scope_id);
        let receipt = format!(
            "## Use receipt\nkind: knowledge-use-receipt\ntopic: {topic}\ncandidate_locator: knowledge/topics/{topic}/candidate.md\ncandidate_digest: sha256:{hash}\nreader: agent-canon\nused_at: {}\nrun: {run}\ntask: {task}\nsource_commit: {}\nresult: applied\n",
            now()?, source_commit()
        );
        if !duplicate {
            let separator = if !old.is_empty() && !old.ends_with('\n') { "\n" } else { "" };
            store.spool.append(&receipt_path, format!("{separator}{receipt}").as_bytes()).map_err(storage)?;
        }
        let scopes = distinct_use_scopes(
            &format!("{all_receipts}{}", if duplicate { String::new() } else { format!("\n{receipt}") }),
            &hash,
        );
        let promoted = scopes.len() >= 2;
        if promoted {
            let skill = skill_content(&topic, body, &hash, &scopes);
            store.spool.write_once(Path::new(&format!("runtime/skills/{topic}/SKILL.md")), skill.as_bytes()).map_err(write_error)?;
            store.runtime.write_once(Path::new(&format!("private-skills/{topic}/SKILL.md")), skill.as_bytes()).map_err(write_error)?;
        }
        let request_reused = store.sync_request()?;
        let mut meta = metadata(
            "knowledge-use-receipt",
            &topic,
            &relative.to_string_lossy().replace('\\', "/"),
            &hash,
            (&run, &task),
            "use",
            if duplicate { "duplicate" } else { "used" },
        );
        meta.insert("promotion".to_string(), if promoted { "private-skill-candidate" } else { "none" }.to_string());
        meta.insert("sync_request".to_string(), if request_reused { "reused" } else { "created" }.to_string());
        emit(&meta)
    })
}

fn git_output(root: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

fn status(args: &Args) -> Result<()> {
    let store = Store::open(args)?;
    let log = log_root(args)?;
    let mut count = 0;
    for family in ["feedback", "knowledge", "runtime", "private-skills"] {
        count += store.spool.files(Path::new(family)).map_err(storage)?.len();
    }
    let mut meta: Metadata = [
        ("schema".to_string(), SCHEMA.to_string()),
        (
            "status".to_string(),
            if count == 0 { "clean" } else { "pending" }.to_string(),
        ),
        ("pending".to_string(), count.to_string()),
        ("log_root".to_string(), log.to_string_lossy().into_owned()),
    ]
    .into_iter()
    .collect();
    if log.exists() {
        meta.insert(
            "branch".to_string(),
            git_output(&log, &["branch", "--show-current"]),
        );
        meta.insert(
            "remote".to_string(),
            git_output(&log, &["remote", "get-url", "origin"]),
        );
    }
    emit(&meta)
}

fn is_content_record(family: &str, path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(family) else {
        return false;
    };
    let components = relative.components().collect::<Vec<_>>();
    match (family, components.as_slice()) {
        (
            "knowledge",
            [Component::Normal(section), Component::Normal(topic), Component::Normal(file)],
        ) => {
            section.to_str() == Some("topics")
                && topic.to_string_lossy().len() <= 96
                && file.to_str() == Some("candidate.md")
        }
        ("feedback", [Component::Normal(topic), Component::Normal(file)]) => {
            topic.to_string_lossy().len() <= 96
                && Path::new(file).extension().and_then(|value| value.to_str()) == Some("md")
        }
        _ => false,
    }
}

fn archived_source_revision(log: &Path, locator: &str) -> (String, String) {
    let output = Command::new("git")
        .arg("-C")
        .arg(log)
        .args(["log", "-1", "--format=%H%x1f%cI", "--"])
        .arg(locator)
        .output();
    let Ok(output) = output else {
        return ("unavailable".to_owned(), "unavailable".to_owned());
    };
    if !output.status.success() {
        return ("unavailable".to_owned(), "unavailable".to_owned());
    }
    let value = String::from_utf8_lossy(&output.stdout);
    let Some((revision, timestamp)) = value.trim().split_once('\u{1f}') else {
        return ("unavailable".to_owned(), "unavailable".to_owned());
    };
    if revision.len() < 40
        || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        || timestamp.is_empty()
    {
        return ("unavailable".to_owned(), "unavailable".to_owned());
    }
    (revision.to_owned(), timestamp.to_owned())
}

fn collect_source_records(store: &Store, log: &Path) -> Result<Vec<SourceRecord>> {
    let mut records = BTreeMap::<String, SourceRecord>::new();
    let mut collect = |root: &RuntimeDirectory, storage_location: &str| -> Result<()> {
        for family in ["knowledge", "feedback"] {
            for path in root.files(Path::new(family)).map_err(storage)? {
                if !is_content_record(family, &path) {
                    continue;
                }
                let locator = path.to_string_lossy().replace('\\', "/");
                let Some(bytes) = root.read_candidate(&path).map_err(storage)? else {
                    continue;
                };
                let content_digest = format!("sha256:{}", digest(&bytes));
                let (source_revision, source_time) = if storage_location == "archived" {
                    let (revision, timestamp) = archived_source_revision(log, &locator);
                    (
                        if revision == "unavailable" {
                            content_digest.clone()
                        } else {
                            revision
                        },
                        timestamp,
                    )
                } else {
                    (content_digest.clone(), "unavailable".to_owned())
                };
                match records.get_mut(&locator) {
                    Some(record)
                        if record.content_digest == content_digest && record.bytes == bytes =>
                    {
                        record.storage.insert(storage_location.to_owned());
                        if storage_location == "archived" {
                            record.source_revision = BTreeSet::from([source_revision]);
                            record.source_time = BTreeSet::from([source_time]);
                        }
                    }
                    Some(_) => {
                        return Err(fail(
                            "content_conflict",
                            "private source locator has conflicting content",
                        ));
                    }
                    None => {
                        records.insert(
                            locator.clone(),
                            SourceRecord {
                                locator,
                                content_digest,
                                bytes,
                                storage: BTreeSet::from([storage_location.to_owned()]),
                                source_revision: BTreeSet::from([source_revision]),
                                source_time: BTreeSet::from([source_time]),
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    };
    collect(&store.spool, "pending")?;
    match RuntimeDirectory::open(log, false) {
        Ok(root) => collect(&root, "archived")?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(storage(error)),
    }
    Ok(records.into_values().collect())
}

#[cfg(feature = "private-content-search")]
fn content_search_result(
    store: &Store,
    log: &Path,
    args: &Args,
) -> Result<private_feedback_index::SearchResult> {
    let sources = wiki::collect_content_sources(store, log)?;
    private_feedback_index::search(
        &store.runtime,
        &store.runtime_root,
        &sources,
        &args.query,
        args.history_search,
    )
    .map_err(|error| fail(error.code, error.detail))
}

#[cfg(feature = "private-content-search")]
fn content_hit_values(result: &private_feedback_index::SearchResult) -> Vec<Value> {
    result
        .hits
        .iter()
        .map(|hit| {
            json!({
                "locator":hit.locator,
                "content_digest":hit.content_digest,
                "status":"indexed",
                "storage":hit.storage,
                "source_revision":hit.source_revision,
                "source_time":hit.source_time,
                "historical":hit.historical,
                "rank":hit.rank
            })
        })
        .collect()
}

#[cfg(feature = "private-content-search")]
fn result_pairs(results: &[Value]) -> BTreeSet<String> {
    results
        .iter()
        .filter_map(|result| {
            Some(format!(
                "{}={}",
                result.get("locator")?.as_str()?,
                result.get("content_digest")?.as_str()?
            ))
        })
        .collect()
}

#[cfg(feature = "private-content-search")]
fn elapsed_ms_us(start: Instant) -> (u64, u64) {
    let elapsed = start.elapsed();
    (
        u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
        u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX),
    )
}

#[cfg(feature = "private-content-search")]
fn search_comparison(args: &Args) -> Result<()> {
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let baseline_start = Instant::now();
        let baseline = metadata_search_results(&store, &log, &args.query)?;
        let (baseline_elapsed_ms, baseline_elapsed_us) = elapsed_ms_us(baseline_start);

        let content_start = Instant::now();
        let content = content_search_result(&store, &log, args)?;
        let (content_wall_elapsed_ms, content_wall_elapsed_us) = elapsed_ms_us(content_start);
        let content_results = content_hit_values(&content);
        let raw_results = content_results
            .iter()
            .filter(|result| {
                result
                    .get("locator")
                    .and_then(Value::as_str)
                    .is_some_and(|locator| !locator.starts_with("knowledge/wiki/"))
            })
            .cloned()
            .collect::<Vec<_>>();
        let derived_results = content_results
            .iter()
            .filter(|result| {
                result
                    .get("locator")
                    .and_then(Value::as_str)
                    .is_some_and(|locator| locator.starts_with("knowledge/wiki/"))
            })
            .cloned()
            .collect::<Vec<_>>();
        let baseline_pairs = result_pairs(&baseline);
        let content_pairs = result_pairs(&content_results);
        let raw_pairs = result_pairs(&raw_results);
        let derived_pairs = result_pairs(&derived_results);
        let shared_pairs = baseline_pairs.intersection(&content_pairs).count();
        let baseline_only_pairs = baseline_pairs.difference(&content_pairs).count();
        let content_only_pairs = content_pairs.difference(&baseline_pairs).count();
        let raw_derived_shared_pairs = raw_pairs.intersection(&derived_pairs).count();
        emit(&json!({
            "schema": SCHEMA,
            "status": "ok",
            "mode": "comparison",
            "backend": "memvid-core@2.0.140",
            "query_fingerprint": format!("sha256:{}", digest(args.query.trim().as_bytes())),
            "baseline": {
                "mode": "metadata_locator",
                "result_count": baseline.len(),
                "unique_record_count": baseline_pairs.len(),
                "latency_ms": baseline_elapsed_ms,
                "latency_us": baseline_elapsed_us,
                "derived_index_storage_bytes": 0,
                "results": baseline,
            },
            "content": {
                "mode": "local_lexical",
                "total_hits": content.total_hits,
                "returned_hits": content_results.len(),
                "truncated": content.truncated,
                "index_storage_bytes": content.index_bytes,
                "index_frames": content.index_frames,
                "index_build_ms": content.index_build_ms,
                "query_elapsed_ms": content.search_elapsed_ms,
                "wall_elapsed_ms": content_wall_elapsed_ms,
                "wall_elapsed_us": content_wall_elapsed_us,
                "raw_evidence": {
                    "unique_record_count": raw_pairs.len(),
                    "results": raw_results,
                },
                "derived_pages": {
                    "unique_page_count": derived_pairs.len(),
                    "results": derived_results,
                },
                "results": content_results,
            },
            "comparison": {
                "shared_records": shared_pairs,
                "metadata_only_records": baseline_only_pairs,
                "content_only_records": content_only_pairs,
                "raw_derived_shared_records": raw_derived_shared_pairs,
            }
        }))
    })
}

#[cfg(feature = "private-content-search")]
fn search_content(args: &Args) -> Result<()> {
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let result = content_search_result(&store, &log, args)?;
        let results = content_hit_values(&result);
        emit(&json!({
            "schema": SCHEMA,
            "status": "ok",
            "mode": "content",
            "backend": "memvid-core@2.0.140",
            "history": args.history_search,
            "total_hits": result.total_hits,
            "returned_hits": results.len(),
            "truncated": result.truncated,
            "index_bytes": result.index_bytes,
            "index_frames": result.index_frames,
            "index_build_ms": result.index_build_ms,
            "search_elapsed_ms": result.search_elapsed_ms,
            "results": results
        }))
    })
}

fn metadata_search_results(store: &Store, log: &Path, query: &str) -> Result<Vec<Value>> {
    let query = query.trim().to_lowercase();
    let mut results = Vec::new();
    let mut collect = |root: &RuntimeDirectory, location: &str| -> Result<()> {
        for family in ["knowledge", "feedback"] {
            for path in root.files(Path::new(family)).map_err(storage)? {
                let locator = path.to_string_lossy().replace('\\', "/");
                if path.extension().and_then(|value| value.to_str()) != Some("md")
                    || (!query.is_empty() && !locator.to_lowercase().contains(&query))
                {
                    continue;
                }
                if let Some(bytes) = root.read(&path).map_err(storage)? {
                    results.push(json!({"locator": locator, "content_digest": format!("sha256:{}", digest(&bytes)), "status": "spooled", "storage": location}));
                }
            }
        }
        Ok(())
    };
    collect(&store.spool, "pending")?;
    match RuntimeDirectory::open(log, false) {
        Ok(root) => collect(&root, "archived")?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(storage(error)),
    }
    Ok(results)
}

fn search(args: &Args) -> Result<()> {
    if args.compare_search {
        #[cfg(feature = "private-content-search")]
        {
            return search_comparison(args);
        }
        #[cfg(not(feature = "private-content-search"))]
        {
            return Err(fail(
                "content_search_unavailable",
                "install the optional private-content-search binary to compare body search",
            ));
        }
    }
    if args.content_search {
        #[cfg(feature = "private-content-search")]
        {
            return search_content(args);
        }
        #[cfg(not(feature = "private-content-search"))]
        {
            return Err(fail(
                "content_search_unavailable",
                "install the optional private-content-search binary to search record bodies",
            ));
        }
    }
    let store = Store::open(args)?;
    let log = log_root(args)?;
    let results = metadata_search_results(&store, &log, &args.query)?;
    emit(&json!({"schema": SCHEMA, "status": "ok", "results": results}))
}

fn execute(args: &Args) -> Result<()> {
    match args.operation.as_str() {
        "add" | "capture" => add(args),
        "read" => read(args),
        "use" => use_knowledge(args),
        "wiki" => wiki::run(args),
        "status" => status(args),
        "search" => search(args),
        "sync" => {
            let store = Store::open(args)?;
            let reused = store.locked(|| store.sync_request())?;
            emit(
                &json!({"schema": SCHEMA, "status": "requested", "execution_plane": "agentcanon_tool_container", "request": "private-feedback-sync", "request_reused": if reused { "yes" } else { "no" }}),
            )
        }
        _ => Err(fail(
            "operation_invalid",
            "private feedback operation is invalid",
        )),
    }
}

pub fn run(args: &[String]) -> i32 {
    let outcome = match parse(args) {
        Ok(None) => {
            println!("Private AgentCanon feedback and knowledge\nagent-canon <knowledge|k> <add|read|use|search|wiki|status|sync>\nagent-canon <feedback|f> <add|capture|status|sync>\nGlobal options: --runtime-root PATH --log-root PATH --run ID --task ID\nadd TOPIC [TEXT ... | --stdin] [--supersedes LOCATOR=SHA256] [--retracts LOCATOR=SHA256]; capture [TEXT ... | --stdin] [--structured-log]\nknowledge read TOPIC|LOCATOR [--show]; knowledge use TOPIC; knowledge search [--query TEXT] [--content --query TEXT [--history] | --compare --query TEXT]\nknowledge wiki revise PAGE --allow-source LOCATOR=SHA256 [--allow-source ...] --stdin [--base-revision SHA256]; wiki read PAGE [--revision SHA256] [--show]; wiki lint [PAGE]");
            return 0;
        }
        Ok(Some(args)) => execute(&args),
        Err(error) => Err(error),
    };
    match outcome {
        Ok(()) => 0,
        Err(error) => {
            eprintln!(
                "{}",
                json!({"schema": SCHEMA, "status": "error", "code": error.code, "detail": error.detail})
            );
            2
        }
    }
}
