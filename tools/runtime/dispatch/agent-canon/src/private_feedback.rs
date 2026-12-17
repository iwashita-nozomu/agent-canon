// @dependency-start
// contract implementation
// responsibility Owns native private feedback/knowledge storage and body-free receipts.
// upstream design ../../../../../documents/runtime/private-feedback-knowledge.md command and storage contract
// upstream implementation runtime_boundary.rs owns handle-relative runtime files and locks
// downstream implementation ../../../../../tests/agent_tools/test_private_feedback.py verifies public behavior
// @dependency-end

use crate::private_feedback_index;
use crate::runtime_boundary::RuntimeDirectory;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

const SCHEMA: &str = "agent-canon.private-feedback.v1";
const REQUEST_SCHEMA: &str = "agent-canon.private-feedback-sync-request.v1";
const REQUEST: &str = "sync-request.json";
const LOCK: &str = "spool/.private-feedback.lock";
const CAPTURE_LIMIT: usize = 16 * 1024;
const WIKI_SCHEMA: &str = "agent-canon.private-wiki-page.v1";
const WIKI_PAGE_LIMIT: usize = 128 * 1024;
type Metadata = BTreeMap<String, String>;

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

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct StoredWikiPage {
    schema: String,
    page: String,
    revision: String,
    parent_revision: Option<String>,
    created_at: String,
    content: WikiDraft,
}

#[derive(Serialize)]
struct WikiRevisionIdentity<'a> {
    parent_revision: Option<&'a str>,
    content: &'a WikiDraft,
}

#[derive(Serialize)]
struct WikiRevisionCommit<'a> {
    schema: &'a str,
    page: &'a str,
    revision: &'a str,
    created_at: &'a str,
}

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
    history_search: bool,
    base_revision: Option<String>,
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
    if args.operation == "wiki" && args.wiki_action == "revise" && !args.stdin {
        return Err(fail("input_required", "wiki revise requires --stdin JSON"));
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
    if !args.supersedes.is_empty() || !args.retracts.is_empty() {
        if !matches!(args.operation.as_str(), "add") || args.stdin == false {
            return Err(fail("usage", "source relations require k/f add --stdin"));
        }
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

fn wiki_now() -> Result<String> {
    OffsetDateTime::now_utc()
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
        let runtime_root = std::fs::canonicalize(&path).map_err(storage)?;
        let spool = runtime
            .child(Path::new("spool/private-feedback"), true)
            .map_err(storage)?;
        spool.make_private().map_err(storage)?;
        Ok(Self {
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

fn active_source_records(
    sources: Vec<private_feedback_index::SourceRecord>,
) -> Result<Vec<private_feedback_index::SourceRecord>> {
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

fn collect_source_records(
    store: &Store,
    log: &Path,
) -> Result<Vec<private_feedback_index::SourceRecord>> {
    let mut records = BTreeMap::<String, private_feedback_index::SourceRecord>::new();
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
                            private_feedback_index::SourceRecord {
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

fn collect_content_sources(
    store: &Store,
    log: &Path,
) -> Result<Vec<private_feedback_index::SourceRecord>> {
    let sources = active_source_records(collect_source_records(store, log)?)?;
    let pages = collect_wiki_pages(store, log)?;
    let page_ids = pages
        .iter()
        .map(|(page, _, _)| page.page.as_str())
        .collect::<BTreeSet<_>>();
    let mut stale_pages = BTreeSet::new();
    for (page, _, _) in &pages {
        let (stale_sources, missing_pages) = wiki_staleness(page, &sources, &page_ids);
        if !stale_sources.is_empty() || !missing_pages.is_empty() {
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
        sources.push(private_feedback_index::SourceRecord {
            locator,
            content_digest: format!("sha256:{}", digest(&bytes)),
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

fn wiki_revision(draft: &WikiDraft, parent_revision: Option<&str>) -> Result<String> {
    let bytes = serde_json::to_vec(&WikiRevisionIdentity {
        parent_revision,
        content: draft,
    })
    .map_err(|_| {
        fail(
            "serialization_failed",
            "private wiki page serialization failed",
        )
    })?;
    Ok(format!("sha256:{}", digest(&bytes)))
}

fn validate_wiki_page(page: &StoredWikiPage, expected_slug: &str) -> Result<()> {
    if page.schema != WIKI_SCHEMA
        || page.page != expected_slug
        || page.content.schema != WIKI_SCHEMA
        || page.revision != wiki_revision(&page.content, page.parent_revision.as_deref())?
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

fn collect_wiki_pages(
    store: &Store,
    log: &Path,
) -> Result<Vec<(StoredWikiPage, Vec<u8>, BTreeSet<String>)>> {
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
    sources: &[private_feedback_index::SourceRecord],
    pages: &BTreeSet<&str>,
) -> (Vec<String>, Vec<String>) {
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
    for citation in page.content.claims.iter().flat_map(|claim| &claim.sources) {
        let key = SourceIdentity {
            locator: citation.locator.clone(),
            content_digest: citation.content_digest.to_ascii_lowercase(),
        };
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
        missing_pages.into_iter().collect(),
    )
}

fn validate_wiki_draft(
    draft: &WikiDraft,
    page: &str,
    sources: &[private_feedback_index::SourceRecord],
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
        }
    }
    if citation_count > 2048 {
        return Err(fail(
            "wiki_page_invalid",
            "private wiki page has too many citations",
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
        validate_wiki_draft(&draft, &page_slug, &sources)?;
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
            .is_some_and(|previous| previous.content == draft);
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
            wiki_revision(&draft, parent_revision.as_deref())?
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
        let marker_bytes = serde_json::to_vec(&WikiRevisionCommit {
            schema: WIKI_SCHEMA,
            page: &page_slug,
            revision: &revision,
            created_at: &stored.created_at,
        })
        .map_err(|_| fail("serialization_failed", "private wiki commit marker serialization failed"))?;
        let marker_created = match read_record_bytes(&store.spool, &log, &marker_path) {
            Ok((existing, _)) if existing == marker_bytes => false,
            Ok(_) => return Err(fail("wiki_revision_conflict", "wiki commit marker differs")),
            Err(error) if error.code == "knowledge_not_found" => {
                store
                    .spool
                    .write_once(&marker_path, &marker_bytes)
                    .map_err(write_error)?;
                true
            }
            Err(error) => return Err(error),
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
        let marker_path = PathBuf::from(wiki_revision_marker_locator(page, &stored.revision));
        let marker_bytes = serde_json::to_vec(&WikiRevisionCommit {
            schema: WIKI_SCHEMA,
            page,
            revision: &stored.revision,
            created_at: &stored.created_at,
        })
        .map_err(|_| {
            fail(
                "serialization_failed",
                "private wiki commit marker serialization failed",
            )
        })?;
        let committed = match read_record_bytes(&store.spool, log, &marker_path) {
            Ok((existing, _)) if existing == marker_bytes => true,
            Ok(_) => return Err(fail("wiki_page_invalid", "wiki commit marker is invalid")),
            Err(error) if error.code == "knowledge_not_found" => {
                current_revision.as_deref() == Some(revision.as_str())
            }
            Err(error) => return Err(error),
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
            let historical = current.is_none_or(|current| current.revision != page.revision);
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
        let (stale_sources, missing_pages) = wiki_staleness(&stored, &sources, &page_ids);
        let mut output = json!({
            "schema": SCHEMA,
            "status": if stale_sources.is_empty() && missing_pages.is_empty() { "current" } else { "stale" },
            "page": stored.page,
            "locator": if historical { wiki_revision_locator(&page_slug, &stored.revision.trim_start_matches("sha256:")) } else { wiki_current_locator(&page_slug) },
            "revision": stored.revision,
            "created_at": stored.created_at,
            "historical": historical,
            "storage": storage,
            "stale_sources": stale_sources,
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
            let (stale_sources, missing_pages) = wiki_staleness(page, &sources, &page_ids);
            if !stale_sources.is_empty() || !missing_pages.is_empty() {
                stale_pages.insert(page.page.clone());
            }
            details.insert(
                page.page.clone(),
                json!({
                    "page": page.page,
                    "revision": page.revision,
                    "created_at": page.created_at,
                    "storage": storage,
                    "status": if stale_sources.is_empty() && missing_pages.is_empty() { "current" } else { "stale" },
                    "stale_sources": stale_sources,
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

fn wiki(args: &Args) -> Result<()> {
    match args.wiki_action.as_str() {
        "revise" => wiki_revise(args),
        "read" => wiki_read(args),
        "lint" => wiki_lint(args),
        _ => Err(fail("usage", "wiki action must be revise, read, or lint")),
    }
}

fn search_content(args: &Args) -> Result<()> {
    let store = Store::open(args)?;
    let log = log_root(args)?;
    store.locked(|| {
        let sources = collect_content_sources(&store, &log)?;
        let result = private_feedback_index::search(
            &store.runtime,
            &store.runtime_root,
            &sources,
            &args.query,
            args.history_search,
        )
        .map_err(|error| fail(error.code, error.detail))?;
        let results = result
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
            .collect::<Vec<_>>();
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

fn search(args: &Args) -> Result<()> {
    if args.content_search {
        return search_content(args);
    }
    let store = Store::open(args)?;
    let log = log_root(args)?;
    let query = args.query.trim().to_lowercase();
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
    match RuntimeDirectory::open(&log, false) {
        Ok(root) => collect(&root, "archived")?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(storage(error)),
    }
    emit(&json!({"schema": SCHEMA, "status": "ok", "results": results}))
}

fn execute(args: &Args) -> Result<()> {
    match args.operation.as_str() {
        "add" | "capture" => add(args),
        "read" => read(args),
        "use" => use_knowledge(args),
        "wiki" => wiki(args),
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
            println!("Private AgentCanon feedback and knowledge\nagent-canon <knowledge|k> <add|read|use|search|wiki|status|sync>\nagent-canon <feedback|f> <add|capture|status|sync>\nGlobal options: --runtime-root PATH --log-root PATH --run ID --task ID\nadd TOPIC [TEXT ... | --stdin] [--supersedes LOCATOR=SHA256] [--retracts LOCATOR=SHA256]; capture [TEXT ... | --stdin] [--structured-log]\nknowledge read TOPIC|LOCATOR [--show]; knowledge use TOPIC; knowledge search [--query TEXT] [--content --query TEXT [--history]]\nknowledge wiki revise PAGE --stdin --base-revision SHA256; wiki read PAGE [--revision SHA256] [--show]; wiki lint [PAGE]");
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
