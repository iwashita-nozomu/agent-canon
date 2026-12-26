// @dependency-start
// contract implementation
// responsibility Resolves read-only archived Eval family paths and selected runtime-local family paths.
// upstream design ../../../../../documents/runtime/runtime-log-archive.md owns archive root and family layout
// upstream implementation log_repository_identity.rs owns stable repository identities after the archive path migration
// upstream implementation runtime_boundary.rs owns external runtime path containment and no-create resolution
// upstream implementation log_repository_identity.rs owns stable source repository keys
// upstream implementation path_expansion.rs expands explicit user paths
// upstream implementation path_resolution.rs resolves the declared private-log root
// upstream implementation python_text.rs provides Python-compatible environment trimming
// downstream implementation eval_accumulation_check.rs reads accumulated hook and eval results
// @dependency-end

//! Read-only archive and runtime-local Eval family paths used by native readers.

use crate::log_repository_identity::{repo_log_key, source_identity_environment};
use crate::python_text::python_strip;
use crate::runtime_boundary::RuntimeSpoolBoundary;
use crate::runtime_boundary::{
    resolve_external_artifact_path, RuntimeArtifactBoundary, RUNTIME_ROOT_ENV,
};
use std::env;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use sha2::{Digest, Sha256};

pub const HOOK_SPOOL_INDEX_NAME: &str = ".spool-index.jsonl";
pub const HOOK_ARCHIVE_DIR_ENV: &str = "AGENT_CANON_HOOK_ARCHIVE_DIR";
pub const HOOK_EVENT_SPOOL_DIR_ENV: &str = "AGENT_CANON_HOOK_EVENT_SPOOL_DIR";
pub const PRIVATE_LOG_ROOT_ENV: &str = "AGENT_CANON_LOG_ROOT";
pub const LOG_ENV_ENV: &str = "AGENT_CANON_LOG_ENV";
pub const LOG_ARCHIVE_PARENT: &str = "archive/agent-canon-log";
pub const CODEX_RUNTIME_CHAT_DIR_NAME: &str = "chats";
pub const CODEX_RUNTIME_INDEX_FILE: &str = "index.jsonl";
pub const NAMESPACE_HASH_LENGTH: usize = 8;
pub const MAX_KEY_LENGTH: usize = 80;
pub const GIT_COMMIT_KEY_LENGTH: usize = 12;
const GIT_HEAD_TIMEOUT: Duration = Duration::from_secs(5);

pub fn log_archive_root(canon_root: &Path, runtime_root: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(override_value) = env::var_os(HOOK_ARCHIVE_DIR_ENV) {
        let override_value = override_value.to_string_lossy();
        let override_value = python_strip(&override_value);
        if !override_value.is_empty() {
            let candidate = crate::path_expansion::expand_user_path(Path::new(override_value))
                .map_err(|error| format!("explicit archive root is unavailable: {error}"))?;
            if candidate.is_absolute() {
                let resolved = resolve_external_artifact_path(canon_root, &candidate)?;
                let declared = env::var_os(PRIVATE_LOG_ROOT_ENV)
                    .map(|value| value.to_string_lossy().into_owned())
                    .map(|value| python_strip(&value).to_owned())
                    .unwrap_or_default();
                if declared.is_empty() {
                    return Err(
                        "absolute archive override must equal the declared private-log mount root"
                            .to_owned(),
                    );
                }
                let declared = crate::path_expansion::expand_user_path(Path::new(&declared))
                    .map_err(|error| format!("explicit archive root is unavailable: {error}"))?;
                let declared = crate::path_resolution::resolve_non_strict(&declared)
                    .map_err(|_| "explicit archive root is unavailable".to_owned())?;
                if declared != resolved {
                    return Err(
                        "absolute archive override must equal the declared private-log mount root"
                            .to_owned(),
                    );
                }
                return Ok(resolved);
            }
            return RuntimeArtifactBoundary::resolve_read_path(
                canon_root,
                runtime_root,
                &candidate,
            );
        }
    }

    let mounted = RuntimeArtifactBoundary::resolve_read_path(
        canon_root,
        runtime_root,
        Path::new(LOG_ARCHIVE_PARENT),
    )?;
    if mounted.is_dir()
        || runtime_root.is_some()
        || env::var_os(crate::runtime_boundary::RUNTIME_ROOT_ENV)
            .is_some_and(|value| !value.is_empty())
    {
        return Ok(mounted);
    }
    Err(format!(
        "AgentCanon log archive root is required; set {HOOK_ARCHIVE_DIR_ENV} or configure {}",
        crate::runtime_boundary::RUNTIME_ROOT_ENV
    ))
}

/// Return the mounted external archive root without creating the runtime root.
pub fn mounted_log_archive_root(
    canon_root: &Path,
    runtime_root: Option<&Path>,
) -> Result<PathBuf, String> {
    RuntimeArtifactBoundary::resolve_read_path(
        canon_root,
        runtime_root,
        Path::new(LOG_ARCHIVE_PARENT),
    )
}

/// Return the restricted host hook-event spool root for one source repository.
pub fn hook_event_spool_root(
    active_root: &Path,
    runtime_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let boundary = RuntimeSpoolBoundary::for_source(active_root, runtime_root, false)?;
    let repository_key = repo_log_key(active_root, &source_identity_environment())
        .map_err(|error| format!("source repository key is unavailable: {error}"))?;
    let relative = env::var_os(HOOK_EVENT_SPOOL_DIR_ENV)
        .map(|value| PathBuf::from(value.to_string_lossy().into_owned()))
        .filter(|value| !value.as_os_str().is_empty())
        .map(|value| value.join(&repository_key))
        .unwrap_or_else(|| PathBuf::from("spool/hook-events").join(&repository_key));
    boundary.resolve(&relative)
}

/// Return the deterministic local environment key used by legacy archive paths.
pub fn log_environment_key(root: &Path) -> String {
    let configured = env::var(LOG_ENV_ENV).unwrap_or_default();
    if !python_strip(&configured).is_empty() {
        return safe_slug(python_strip(&configured));
    }
    for name in [
        "DEVCONTAINER_PROJECT_NAME",
        "COMPOSE_PROJECT_NAME",
        "CODESPACE_NAME",
        "HOSTNAME",
    ] {
        if let Ok(value) = env::var(name) {
            if !python_strip(&value).is_empty() {
                return safe_slug(python_strip(&value));
            }
        }
    }
    let canonical =
        crate::path_resolution::resolve_non_strict(root).unwrap_or_else(|_| root.into());
    safe_slug(
        canonical
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("agent-canon"),
    )
}

/// Return a source-compatible lowercase path segment.
pub fn safe_slug(value: &str) -> String {
    static INVALID: OnceLock<regex::Regex> = OnceLock::new();
    let invalid = INVALID
        .get_or_init(|| regex::Regex::new(r"[^A-Za-z0-9_.-]+").expect("static slug pattern"));
    let folded = invalid.replace_all(value, "-").to_ascii_lowercase();
    let slug = folded.trim_matches(['.', '_', '-']);
    let slug = slug.chars().take(MAX_KEY_LENGTH).collect::<String>();
    let slug = slug.trim_matches(['.', '_', '-']);
    if slug.is_empty() {
        "unknown".to_owned()
    } else {
        slug.to_owned()
    }
}

pub fn short_hash(value: &str) -> String {
    Sha256::digest(value.as_bytes())[..NAMESPACE_HASH_LENGTH / 2]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Return the active Codex chat/session trace identifier when one is supplied.
pub fn codex_trace_key() -> String {
    [
        "CODEX_THREAD_ID",
        "CODEX_SESSION_ID",
        "CODEX_CONVERSATION_ID",
    ]
    .iter()
    .find_map(|name| {
        env::var(name)
            .ok()
            .map(|value| python_strip(&value).to_owned())
            .filter(|value| !value.is_empty())
    })
    .unwrap_or_default()
}

/// Return Git HEAD only when the requested directory is the Git toplevel.
pub fn source_git_head(source_root: &Path) -> String {
    let Ok(Some(text)) = crate::git_read::output(
        source_root,
        &["rev-parse", "--show-toplevel", "--verify", "HEAD"],
        GIT_HEAD_TIMEOUT,
    ) else {
        return String::new();
    };
    let mut lines = text.lines();
    let (Some(discovered), Some(head), None) = (lines.next(), lines.next(), lines.next()) else {
        return String::new();
    };
    match (
        std::fs::canonicalize(source_root),
        std::fs::canonicalize(discovered),
    ) {
        (Ok(requested), Ok(actual)) if requested == actual => head.trim().to_owned(),
        _ => String::new(),
    }
}

/// Return the AgentCanon source commit key used in hook and runtime filenames.
pub fn agent_canon_git_commit_key(canon_root: &Path) -> String {
    git_commit_key(&source_git_head(canon_root))
}

fn git_commit_key(head: &str) -> String {
    if head.is_empty() {
        "no-git-head".to_owned()
    } else {
        safe_slug(&head.chars().take(GIT_COMMIT_KEY_LENGTH).collect::<String>())
    }
}

pub fn hook_log_file_name(hook_name: &str, canon_root: &Path) -> String {
    format!(
        "{}-{}.jsonl",
        safe_slug(hook_name),
        agent_canon_git_commit_key(canon_root)
    )
}

pub fn agent_report_archive_dir(
    active_root: &Path,
    canon_root: &Path,
    runtime_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let source_key = repo_log_key(active_root, &source_identity_environment())
        .map_err(|error| format!("source repository key is unavailable: {error}"))?;
    Ok(log_archive_root(canon_root, runtime_root)?
        .join("agent-reports")
        .join(source_key))
}

/// Derive the body and index from the same revision and repository as the record.
pub(crate) fn summary_paths(
    archive: &Path,
    repository: &str,
    thread: &str,
    head: &str,
) -> (PathBuf, PathBuf) {
    let root = archive.join("codex-runtime").join(repository);
    let body = root
        .join(CODEX_RUNTIME_CHAT_DIR_NAME)
        .join(safe_slug(thread))
        .join(format!("summary-{}.jsonl", git_commit_key(head)));
    (body, root.join(CODEX_RUNTIME_INDEX_FILE))
}

/// Resolve the existing active report family for a native Eval producer.
pub fn eval_results_dir(
    canon_root: &Path,
    family: &str,
    runtime_root: Option<&Path>,
) -> Result<PathBuf, String> {
    let canon_root = canonical_source_root(canon_root)?;
    Ok(log_archive_root(&canon_root, runtime_root)?
        .join("eval-results")
        .join(safe_slug(family)))
}

/// Preserve the archive owner's declared marker-to-checkout mapping.
pub fn canonical_source_root(root: &Path) -> Result<PathBuf, String> {
    let resolved = crate::path_resolution::resolve_non_strict(root)?;
    for (marker, depth) in [
        (
            "tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs",
            5,
        ),
        ("eval/definitions/README.md", 2),
        ("documents/runtime/runtime-log-archive.md", 2),
    ] {
        let marker = resolved.join(marker);
        if marker.is_file() {
            let marker = crate::path_resolution::resolve_non_strict(&marker)?;
            return marker
                .ancestors()
                .nth(depth + 1)
                .map(Path::to_path_buf)
                .ok_or_else(|| "archive source marker has insufficient parents".to_owned());
        }
    }
    Ok(resolved)
}

/// Return the canonical eval directory for one family.
pub fn eval_result_search_dirs(
    canon_root: &Path,
    family: &str,
    runtime_root: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let family_slug = safe_slug(family);
    let archive_root = log_archive_root(canon_root, runtime_root)?;
    Ok(vec![archive_root.join("eval-results").join(family_slug)])
}

/// Resolve one optional Eval result directory owned by the external runtime root.
///
/// This location is local runtime evidence, separate from the `agent-canon-log` archive.
pub fn runtime_eval_result_search_dir(
    canon_root: &Path,
    runtime_root: Option<&Path>,
    family: &str,
) -> Result<Option<PathBuf>, String> {
    if runtime_root.is_none() && env::var_os(RUNTIME_ROOT_ENV).is_none_or(|value| value.is_empty())
    {
        return Ok(None);
    }
    let path = Path::new("eval-results").join(safe_slug(family));
    RuntimeArtifactBoundary::resolve_read_path(canon_root, runtime_root, &path).map(Some)
}

/// Return current repository-scoped hook directories across the archive.
pub fn hook_result_search_dirs(
    canon_root: &Path,
    runtime_root: Option<&Path>,
) -> Result<Vec<PathBuf>, String> {
    let root = log_archive_root(canon_root, runtime_root)?.join("hook-runs");
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut dirs = Vec::new();
    for entry in std::fs::read_dir(&root).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        if entry.file_type().map_err(|err| err.to_string())?.is_dir()
            && entry.file_name() != "legacy-import"
        {
            dirs.push(entry.path());
        }
    }
    dirs.sort();
    Ok(dirs)
}

#[cfg(test)]
mod source_root_tests {
    use super::*;
    use crate::log_repository_identity::{
        SOURCE_REMOTE_ENV, SOURCE_REMOTE_NAME_ENV, STABLE_ID_ENV,
    };
    use std::fs;

    #[test]
    fn each_declared_marker_maps_to_the_source_checkout() {
        for marker in [
            "tools/runtime/dispatch/agent-canon/src/log_repository_identity.rs",
            "eval/definitions/README.md",
            "documents/runtime/runtime-log-archive.md",
        ] {
            let temporary = tempfile::tempdir().unwrap();
            let source = fs::canonicalize(temporary.path()).unwrap();
            let path = source.join(marker);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "marker\n").unwrap();
            assert_eq!(canonical_source_root(&source).unwrap(), source);
        }
    }

    #[test]
    fn consumer_root_is_retained_without_searching_vendor() {
        let temporary = tempfile::tempdir().unwrap();
        let source = fs::canonicalize(temporary.path()).unwrap();
        let nested = source.join("vendor/agent-canon/eval/definitions");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("README.md"), "marker\n").unwrap();
        assert_eq!(canonical_source_root(&source).unwrap(), source);
    }

    #[test]
    fn optional_runtime_eval_family_stays_inside_the_selected_runtime_root() {
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("source");
        let runtime = temporary.path().join("runtime");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir_all(&runtime).unwrap();
        let source = fs::canonicalize(source).unwrap();
        let runtime = fs::canonicalize(runtime).unwrap();
        assert_eq!(
            runtime_eval_result_search_dir(&source, Some(&runtime), "oat-step-diagnosis").unwrap(),
            Some(runtime.join("eval-results/oat-step-diagnosis"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolved_marker_identity_selects_the_actual_checkout() {
        let temporary = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(temporary.path()).unwrap();
        let source = base.join("source");
        let alias = base.join("alias");
        let relative = "eval/definitions/README.md";
        fs::create_dir_all(source.join("eval/definitions")).unwrap();
        fs::create_dir_all(alias.join("eval/definitions")).unwrap();
        fs::write(source.join(relative), "marker\n").unwrap();
        std::os::unix::fs::symlink(source.join(relative), alias.join(relative)).unwrap();
        assert_eq!(canonical_source_root(&alias).unwrap(), source);
    }

    #[test]
    fn migrated_path_owner_preserves_repository_and_runtime_layouts() {
        if std::env::var_os("AGENT_CANON_TEST_ARCHIVE_LAYOUT_ISOLATED").is_none() {
            let mut command = std::process::Command::new(std::env::current_exe().unwrap());
            command.args(["--exact","eval_archive_paths::source_root_tests::migrated_path_owner_preserves_repository_and_runtime_layouts","--nocapture"])
                .env("AGENT_CANON_TEST_ARCHIVE_LAYOUT_ISOLATED","1");
            for name in [
                HOOK_ARCHIVE_DIR_ENV,
                PRIVATE_LOG_ROOT_ENV,
                SOURCE_REMOTE_ENV,
                SOURCE_REMOTE_NAME_ENV,
                STABLE_ID_ENV,
            ] {
                command.env_remove(name);
            }
            let output = command.output().expect("isolated archive input process");
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        let temporary = tempfile::tempdir().unwrap();
        let source = temporary.path().join("consumer");
        let canon = temporary.path().join("agent-canon");
        let runtime = temporary.path().join("runtime");
        std::fs::create_dir_all(source.join(".git")).unwrap();
        std::fs::create_dir_all(&canon).unwrap();
        std::fs::create_dir_all(&runtime).unwrap();
        let runtime = runtime.canonicalize().unwrap();
        std::fs::write(
            source.join(".git/config"),
            "[remote \"origin\"]\nurl = https://github.com/example/consumer.git\n",
        )
        .unwrap();

        let environment = source_identity_environment();
        let key = repo_log_key(&source, &environment).unwrap();
        assert_eq!(
            key,
            crate::log_repository_identity::stable_source_repository_id(
                "https://github.com/example/consumer.git"
            )
            .unwrap()
        );
        let archive = mounted_log_archive_root(&canon, Some(&runtime)).unwrap();
        assert_eq!(archive, runtime.join("archive").join("agent-canon-log"));
        let hook_root = archive.join("hook-runs");
        let mut current = vec![hook_root.join(&key), hook_root.join("other-source")];
        current.sort();
        for directory in &current {
            fs::create_dir_all(directory).unwrap();
        }
        fs::create_dir_all(hook_root.join("legacy-import")).unwrap();
        fs::write(hook_root.join("unscoped.jsonl"), "old").unwrap();
        assert_eq!(
            hook_result_search_dirs(&canon, Some(&runtime)).unwrap(),
            current
        );
        assert_eq!(
            eval_result_search_dirs(&canon, "workflow-selection", Some(&runtime)).unwrap(),
            vec![archive.join("eval-results/workflow-selection")]
        );
        assert_eq!(
            hook_event_spool_root(&source, Some(&runtime)).unwrap(),
            runtime.join("spool/hook-events").join(&key)
        );
        assert_eq!(
            agent_report_archive_dir(&source, &canon, Some(&runtime)).unwrap(),
            archive.join("agent-reports").join(&key)
        );
        let (body, index) = summary_paths(&archive, &key, "conversation-1", "");
        assert_eq!(
            index,
            archive.join("codex-runtime").join(&key).join("index.jsonl")
        );
        assert_eq!(
            body,
            archive
                .join("codex-runtime")
                .join(&key)
                .join("chats/conversation-1/summary-no-git-head.jsonl")
        );
        assert_eq!(
            hook_log_file_name("SessionStart", &canon),
            "sessionstart-no-git-head.jsonl"
        );
        assert_eq!(safe_slug("  Team / Project  "), "team-project");
        assert_eq!(safe_slug("---"), "unknown");
        assert_eq!(short_hash("archive"), "0eb3e36b");
    }
}
