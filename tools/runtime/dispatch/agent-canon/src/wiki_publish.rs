// @dependency-start
// contract implementation
// responsibility Publishes source-bound wiki page sets through Git and Pandoc.
// upstream design ../../../../../agents/skills/wiki-publication.md owns publication and reviewer authority
// upstream implementation ./runtime_boundary.rs owns external staging and atomic output
// downstream implementation ../tests/publication_cli_native.rs verifies native CLI behavior
// @dependency-end

use crate::path_resolution::resolve_non_strict;
use crate::python_cli_options::{resolve_long_option_prefix, LongOptionError};
use crate::runtime_boundary::RuntimeArtifactBoundary;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const USAGE: &str = "usage: agent-canon wiki-publish --wiki-root PATH --source-root PATH --source-commit SHA --repo OWNER/REPO --writer NAME --reviewer NAME [--expected-page-set-digest SHA256] [--summary-out PATH]";
const MARKER: &str = "<!-- AGENT_CANON_WIKI_SOURCE_COMMIT=";

#[derive(Debug)]
struct Failure {
    message: String,
    next_action: &'static str,
}
type Result<T> = std::result::Result<T, Failure>;
fn failure(message: impl Into<String>, next_action: &'static str) -> Failure {
    Failure {
        message: message.into(),
        next_action,
    }
}
fn storage(error: impl std::fmt::Display) -> Failure {
    failure(error.to_string(), "investigate_failure")
}

#[derive(Clone)]
struct Options {
    source: PathBuf,
    wiki: PathBuf,
    commit: String,
    repo: String,
    writer: String,
    reviewer: String,
    digest: Option<String>,
    summary: Option<PathBuf>,
}
struct Output {
    code: i32,
    stdout: String,
    stderr: String,
}
trait Runner {
    fn execute(&mut self, args: &[OsString], cwd: &Path) -> std::io::Result<Output>;
}
struct SystemRunner;
impl Runner for SystemRunner {
    fn execute(&mut self, args: &[OsString], cwd: &Path) -> std::io::Result<Output> {
        let output = Command::new(&args[0])
            .args(&args[1..])
            .current_dir(cwd)
            .output()?;
        Ok(Output {
            code: output.status.code().unwrap_or(1),
            stdout: String::from_utf8_lossy(&output.stdout).into(),
            stderr: String::from_utf8_lossy(&output.stderr).into(),
        })
    }
}
fn command(
    runner: &mut impl Runner,
    args: &[OsString],
    cwd: &Path,
    next: &'static str,
) -> Result<String> {
    let output = runner
        .execute(args, cwd)
        .map_err(|error| failure(error.to_string(), next))?;
    if output.code != 0 {
        return Err(failure(
            format!(
                "command failed: {}\n{}",
                args.iter()
                    .map(|argument| argument.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(" "),
                output.stderr.chars().take(4000).collect::<String>()
            ),
            next,
        ));
    }
    Ok(output.stdout)
}
fn git(runner: &mut impl Runner, args: &[&str], cwd: &Path, next: &'static str) -> Result<String> {
    let mut argv = vec!["git".into()];
    argv.extend(args.iter().map(|value| (*value).into()));
    command(runner, &argv, cwd, next).map(|value| crate::python_text::python_strip(&value).into())
}
fn slug(value: &str) -> String {
    let value = crate::python_text::python_strip(value);
    let value = value
        .strip_prefix("git@github.com:")
        .or_else(|| value.strip_prefix("https://github.com/"))
        .unwrap_or(value);
    value.strip_suffix(".git").unwrap_or(value).into()
}
fn github_repository(value: &str) -> Option<String> {
    let value = crate::python_text::python_strip(value);
    let path = value
        .strip_prefix("https://github.com/")
        .or_else(|| value.strip_prefix("git@github.com:"))?;
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut parts = path.split('/');
    let owner = parts.next()?;
    let repository = parts.next()?;
    if owner.is_empty()
        || repository.is_empty()
        || parts.next().is_some()
        || owner.chars().any(char::is_whitespace)
        || repository.chars().any(char::is_whitespace)
    {
        return None;
    }
    Some(format!("{owner}/{repository}"))
}
fn prepare(
    options: &Options,
    runner: &mut impl Runner,
) -> Result<(String, BTreeMap<PathBuf, Vec<u8>>)> {
    let mut pages = Vec::new();
    for entry in fs::read_dir(&options.wiki).map_err(storage)? {
        let entry = entry.map_err(storage)?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|value| value.to_string_lossy().eq_ignore_ascii_case("md"))
        {
            pages.push(path);
        }
    }
    pages.sort();
    if pages.is_empty() {
        return Err(failure(
            "no top-level markdown pages found in wiki root",
            "inventory_wiki_markdown_pages",
        ));
    }
    let missing: Vec<_> = ["Home.md", "_Footer.md", "_Sidebar.md"]
        .iter()
        .filter(|name| {
            !pages
                .iter()
                .any(|page| page.file_name().is_some_and(|value| value == **name))
        })
        .copied()
        .collect();
    if !missing.is_empty() {
        return Err(failure(
            format!("required wiki pages are missing: {}", missing.join(", ")),
            "add_required_wiki_pages",
        ));
    }
    let mut hasher = Sha256::new();
    let mut prepared = BTreeMap::new();
    for page in pages {
        let text = command(
            runner,
            &[
                "quarto".into(),
                "pandoc".into(),
                "--from=gfm+tex_math_dollars+yaml_metadata_block".into(),
                "--to=gfm+yaml_metadata_block".into(),
                "--standalone".into(),
                "--wrap=preserve".into(),
                "--".into(),
                page.as_os_str().to_owned(),
            ],
            &options.source,
            "format_source_page",
        )?;
        let marker = text.lines().find_map(|line| {
            line.strip_prefix(MARKER)
                .map(|value| value.strip_suffix("-->").unwrap_or(value))
        });
        if marker != Some(options.commit.as_str()) {
            return Err(failure(
                format!(
                    "wiki source marker mismatch for {:?}: observed={marker:?}, expected={:?}",
                    page.file_name().unwrap_or_default(),
                    options.commit
                ),
                "rewrite_source_marker_before_publish",
            ));
        }
        let bytes = text.into_bytes();
        hasher.update(
            format!(
                "{}\0{}\0",
                page.file_name().unwrap_or_default().to_string_lossy(),
                bytes.len()
            )
            .as_bytes(),
        );
        hasher.update(&bytes);
        prepared.insert(page, bytes);
    }
    Ok((format!("{:x}", hasher.finalize()), prepared))
}
fn publish(
    options: &Options,
    configured_runtime: Option<&Path>,
    runner: &mut impl Runner,
) -> Result<Value> {
    if options.writer == options.reviewer {
        return Err(failure(
            "writer and reviewer must be different identities",
            "set_an_independent_reviewer",
        ));
    }
    if options.commit.len() != 40
        || !options
            .commit
            .bytes()
            .all(|value| value.is_ascii_digit() || (b'a'..=b'f').contains(&value))
    {
        return Err(failure(
            format!("invalid source commit identity: {:?}", options.commit),
            "pin_an_exact_full_sha1_source_commit",
        ));
    }
    let repository = slug(&options.repo);
    let repository_parts = repository.split('/').collect::<Vec<_>>();
    if repository_parts.len() != 2 || repository_parts.iter().any(|part| part.is_empty()) {
        return Err(failure(
            "invalid source repository slug",
            "pass_repo_in_owner_name_form",
        ));
    }
    let configured = configured_runtime.ok_or_else(|| {
        failure(
            "wiki-publication: explicit runtime root is required",
            "investigate_failure",
        )
    })?;
    let runtime = RuntimeArtifactBoundary::for_source(&options.source, Some(configured), false)
        .map_err(storage)?;
    let mut options = options.clone();
    options.wiki = runtime.resolve(&options.wiki).map_err(storage)?;
    if git(
        runner,
        &["cat-file", "-t", &options.commit],
        &options.source,
        "source_commit_not_found_in_source_repo",
    )? != "commit"
    {
        return Err(failure(
            format!(
                "source commit {:?} is not a commit in source repo",
                options.commit
            ),
            "source_commit_not_found_in_source_repo",
        ));
    }
    let remote = format!("https://github.com/{repository}.wiki.git");
    let cwd = std::env::current_dir().map_err(storage)?;
    let heads = git(
        runner,
        &["ls-remote", "--symref", &remote, "HEAD"],
        &cwd,
        "default_branch_unavailable",
    )?;
    let branch = heads
        .lines()
        .find_map(|line| {
            let line = line.strip_prefix("ref:")?.trim_start();
            let (reference, target) = line.split_once('\t')?;
            (target == "HEAD" && !reference.chars().any(char::is_whitespace))
                .then(|| reference.strip_prefix("refs/heads/"))
                .flatten()
        })
        .ok_or_else(|| {
            failure(
                "default wiki branch is unavailable from remote symref",
                "default_branch_unavailable",
            )
        })?
        .to_owned();
    if !options.wiki.exists() {
        git(
            runner,
            &[
                "clone",
                "--depth",
                "1",
                "--branch",
                &branch,
                &remote,
                &options.wiki.to_string_lossy(),
            ],
            &options.source,
            "prepare_wiki_sidecar_clone",
        )?;
    }
    if git(
        runner,
        &["rev-parse", "--is-inside-work-tree"],
        &options.wiki,
        "wiki_root_not_a_git_worktree",
    )? != "true"
    {
        return Err(failure(
            format!(
                "wiki_root is not a git repository: {}",
                options.wiki.display()
            ),
            "wiki_root_not_a_git_worktree",
        ));
    }
    let origin = git(
        runner,
        &["remote", "get-url", "origin"],
        &options.wiki,
        "wiki_target_unavailable",
    )?;
    let push_origin = git(
        runner,
        &["remote", "get-url", "--push", "origin"],
        &options.wiki,
        "wiki_target_unavailable",
    )?;
    let expected_repository = format!("{repository}.wiki");
    let matches_target = |value: &str| {
        github_repository(value)
            .is_some_and(|value| value.eq_ignore_ascii_case(&expected_repository))
    };
    if !matches_target(&origin) || !matches_target(&push_origin) {
        return Err(failure(
            format!(
                "wiki fetch/push origin ({origin:?}, {push_origin:?}) does not match expected remote {remote:?}"
            ),
            "wiki_target_mismatch",
        ));
    }
    let current = git(
        runner,
        &["branch", "--show-current"],
        &options.wiki,
        "ensure_default_wiki_branch_is_active",
    )?;
    if current != branch {
        return Err(failure(
            format!("expected default branch {branch:?}, but checked out {current:?}"),
            "checkout_default_wiki_branch_before_publish",
        ));
    }
    let local = git(
        runner,
        &["rev-parse", "HEAD"],
        &options.wiki,
        "read_local_wiki_head",
    )?;
    let remote_head = git(
        runner,
        &["ls-remote", &remote, &format!("refs/heads/{branch}")],
        &cwd,
        "read_remote_wiki_head",
    )?;
    let remote_head = remote_head
        .split_whitespace()
        .next()
        .ok_or_else(|| failure("remote wiki head is unavailable", "read_remote_wiki_head"))?;
    if local != remote_head {
        return Err(failure(
            format!("local wiki head {local:?} does not match remote {remote_head:?}"),
            "wiki_sidecar_head_mismatch",
        ));
    }
    if !git(
        runner,
        &["status", "--porcelain", "--untracked-files=all"],
        &options.wiki,
        "inspect_wiki_worktree",
    )?
    .is_empty()
    {
        return Err(failure(
            "wiki sidecar contains existing local changes",
            "preserve_or_resolve_wiki_sidecar_changes",
        ));
    }
    let (digest, prepared) = prepare(&options, runner)?;
    let mut summary = json!({"action":"publish","repo":repository,"wiki_root":options.wiki,"wiki_remote":remote,"default_branch":branch,"source_commit":options.commit,"page_set_digest":digest,"page_count":prepared.len(),"writer":options.writer,"reviewer":options.reviewer});
    let Some(expected) = &options.digest else {
        summary["state"] = json!("PREPARE_OK");
        summary["next_action"] = json!("obtain_independent_reviewer_approval_for_page_set_digest");
        return Ok(summary);
    };
    if expected != &digest {
        return Err(failure(
            "wiki page-set digest does not match reviewer-approved digest",
            "page_set_digest_mismatch",
        ));
    }
    let mut changed = Vec::new();
    for (page, bytes) in &prepared {
        if fs::read(page).map_err(storage)?.as_slice() != bytes.as_slice() {
            changed.push(page.clone());
        }
    }
    if changed.is_empty() {
        summary["state"] = json!("NO_CHANGES");
        summary["next_action"] = json!("no_wiki_publication_needed");
        return Ok(summary);
    }
    for (page, bytes) in &prepared {
        runtime
            .atomic_write_bytes(page, bytes, 0o644)
            .map_err(storage)?;
    }
    git(
        runner,
        &["config", "user.name", &options.writer],
        &options.wiki,
        "set_git_user_name",
    )?;
    git(
        runner,
        &[
            "config",
            "user.email",
            &format!("{}@example.invalid", options.writer),
        ],
        &options.wiki,
        "set_git_user_email",
    )?;
    let mut add = vec!["git".into(), "add".into(), "--".into()];
    add.extend(
        changed
            .iter()
            .map(|page| page.file_name().unwrap_or_default().to_owned()),
    );
    command(runner, &add, &options.wiki, "stage_wiki_page_set")?;
    git(
        runner,
        &[
            "commit",
            "-m",
            &format!("Publish wiki pages for source {}", options.commit),
        ],
        &options.wiki,
        "commit_formatted_wiki_pages",
    )?;
    let local = git(
        runner,
        &["rev-parse", "HEAD"],
        &options.wiki,
        "read_local_wiki_head",
    )?;
    git(
        runner,
        &["push", "origin", &format!("HEAD:{branch}")],
        &options.wiki,
        "push_default_wiki_branch",
    )?;
    let remote_head = git(
        runner,
        &["ls-remote", &remote, &format!("refs/heads/{branch}")],
        &cwd,
        "read_remote_wiki_head",
    )?;
    let remote_head = remote_head
        .split_whitespace()
        .next()
        .ok_or_else(|| failure("remote wiki head is unavailable", "read_remote_wiki_head"))?;
    if remote_head != local {
        return Err(failure(
            format!("remote readback {remote_head:?} does not match local {local:?}"),
            "retry_with_exact_default_branch_readback",
        ));
    }
    summary["state"] = json!("PUBLISHED");
    summary["local_head"] = json!(local);
    summary["remote_head"] = json!(remote_head);
    summary["next_action"] = json!("read_exact_remote_page_set_head");
    Ok(summary)
}
pub fn run(args: &[String]) -> i32 {
    let names = [
        "--wiki-root",
        "--source-root",
        "--source-commit",
        "--repo",
        "--writer",
        "--reviewer",
        "--expected-page-set-digest",
        "--summary-out",
        "--help",
    ];
    let choices: Vec<_> = names.iter().map(|&name| (name, name)).collect();
    let mut values = BTreeMap::new();
    let mut index = 0;
    while index < args.len() {
        if args[index] == "-h" {
            println!("{USAGE}");
            return 0;
        }
        let (name, inline) = args[index]
            .split_once('=')
            .map_or((args[index].as_str(), None), |(name, value)| {
                (name, Some(value))
            });
        let name = match resolve_long_option_prefix(name, &choices) {
            Ok(name) => name,
            Err(error) => {
                let detail = match error {
                    LongOptionError::Unrecognized => {
                        format!("unrecognized arguments: {}", args[index])
                    }
                    LongOptionError::Ambiguous(matches) => format!(
                        "ambiguous option: {name} could match {}",
                        matches.join(", ")
                    ),
                };
                eprintln!("{USAGE}\n{detail}");
                return 2;
            }
        };
        if name == "--help" {
            println!("{USAGE}");
            return 0;
        }
        let value = if let Some(value) = inline {
            value
        } else {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("{USAGE}\nargument {name}: expected one argument");
                return 2;
            };
            value
        };
        values.insert(name, value.to_owned());
        index += 1;
    }
    for name in &names[..6] {
        if !values.contains_key(name) {
            eprintln!("{USAGE}\nrequired argument: {name}");
            return 2;
        }
    }
    let result = (|| {
        let options = Options {
            source: resolve_non_strict(Path::new(&values["--source-root"])).map_err(storage)?,
            wiki: resolve_non_strict(Path::new(&values["--wiki-root"])).map_err(storage)?,
            commit: values["--source-commit"].clone(),
            repo: values["--repo"].clone(),
            writer: values["--writer"].clone(),
            reviewer: values["--reviewer"].clone(),
            digest: values.get("--expected-page-set-digest").cloned(),
            summary: values.get("--summary-out").map(PathBuf::from),
        };
        let configured = std::env::var_os("AGENT_CANON_RUNTIME_ROOT")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let summary_runtime = if let Some(path) = &options.summary {
            let configured = configured.as_deref().ok_or_else(|| {
                failure(
                    "wiki-publication: explicit runtime root is required",
                    "investigate_failure",
                )
            })?;
            let runtime =
                RuntimeArtifactBoundary::for_source(&options.source, Some(configured), false)
                    .map_err(storage)?;
            runtime.resolve(path).map_err(storage)?;
            Some(runtime)
        } else {
            None
        };
        let summary = publish(&options, configured.as_deref(), &mut SystemRunner)?;
        if let (Some(path), Some(runtime)) = (&options.summary, summary_runtime) {
            runtime
                .atomic_write_bytes(
                    path,
                    &serde_json::to_vec_pretty(&summary).map_err(storage)?,
                    0o644,
                )
                .map_err(storage)?;
        }
        Ok::<_, Failure>(summary)
    })();
    match result {
        Ok(summary) => {
            println!("{summary}");
            0
        }
        Err(error) => {
            println!(
                "{}",
                json!({"message":error.message,"next_action":error.next_action})
            );
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeRunner {
        kind: String,
        heads: String,
        local: String,
        remote: String,
        origin: String,
        status: String,
        format_output: bool,
        remote_after_push: Option<String>,
        remote_reads: usize,
        calls: Vec<Vec<String>>,
    }
    impl Runner for FakeRunner {
        fn execute(&mut self, args: &[OsString], _: &Path) -> std::io::Result<Output> {
            self.calls.push(
                args.iter()
                    .map(|argument| argument.to_string_lossy().into_owned())
                    .collect(),
            );
            let stdout = match args.get(1).and_then(|argument| argument.to_str()) {
                Some("pandoc") => {
                    let text = fs::read_to_string(args.last().unwrap())?;
                    if self.format_output {
                        format!("{text}\n<!-- formatted -->\n")
                    } else {
                        text
                    }
                }
                Some("cat-file") => self.kind.clone(),
                Some("ls-remote") if args.get(2).is_some_and(|value| value == "--symref") => {
                    self.heads.clone()
                }
                Some("ls-remote") => {
                    self.remote_reads += 1;
                    if self.remote_reads > 1 {
                        self.remote_after_push
                            .clone()
                            .unwrap_or_else(|| self.remote.clone())
                    } else {
                        self.remote.clone()
                    }
                }
                Some("rev-parse")
                    if args
                        .get(2)
                        .is_some_and(|value| value == "--is-inside-work-tree") =>
                {
                    "true".into()
                }
                Some("rev-parse") => self.local.clone(),
                Some("remote") => self.origin.clone(),
                Some("branch") => "main".into(),
                Some("status") => self.status.clone(),
                _ => String::new(),
            };
            Ok(Output {
                code: 0,
                stdout,
                stderr: String::new(),
            })
        }
    }
    fn fixture() -> (tempfile::TempDir, Options, PathBuf, FakeRunner) {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path().canonicalize().unwrap();
        let source = root.join("source");
        fs::create_dir(&source).unwrap();
        let runtime = root.join("runtime");
        let wiki = runtime.join("wiki");
        fs::create_dir_all(&wiki).unwrap();
        let commit = "a".repeat(40);
        for name in ["Home.md", "_Sidebar.md", "_Footer.md"] {
            fs::write(wiki.join(name), format!("# Home\n\n{MARKER}{commit}-->\n")).unwrap();
        }
        let options = Options {
            source,
            wiki,
            commit,
            repo: "iwashita-nozomu/agent-canon".into(),
            writer: "alice".into(),
            reviewer: "bob".into(),
            digest: None,
            summary: None,
        };
        let runner = FakeRunner {
            kind: "commit".into(),
            heads: "ref: refs/heads/main\tHEAD\n".into(),
            local: "c".repeat(40),
            remote: format!("{}\trefs/heads/main\n", "c".repeat(40)),
            origin: "https://github.com/iwashita-nozomu/agent-canon.wiki.git".into(),
            ..Default::default()
        };
        (temporary, options, runtime, runner)
    }
    fn independent_digest(options: &Options) -> String {
        let mut digest = Sha256::new();
        for name in ["Home.md", "_Footer.md", "_Sidebar.md"] {
            let bytes = fs::read(options.wiki.join(name)).unwrap();
            digest.update(format!("{name}\0{}\0", bytes.len()));
            digest.update(bytes);
        }
        format!("{:x}", digest.finalize())
    }
    fn formatted_digest(options: &Options) -> String {
        let mut digest = Sha256::new();
        for name in ["Home.md", "_Footer.md", "_Sidebar.md"] {
            let bytes = format!(
                "{}\n<!-- formatted -->\n",
                fs::read_to_string(options.wiki.join(name)).unwrap()
            );
            digest.update(format!("{name}\0{}\0", bytes.len()));
            digest.update(bytes.as_bytes());
        }
        format!("{:x}", digest.finalize())
    }
    #[test]
    fn source_identity_must_resolve_to_commit() {
        let (_temporary, options, runtime, mut runner) = fixture();
        runner.kind = "tree".into();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "source_commit_not_found_in_source_repo"
        );
        assert_eq!(runner.calls.len(), 1);
    }
    #[test]
    fn missing_remote_default_is_a_typed_failure() {
        let (_temporary, options, runtime, mut runner) = fixture();
        runner.heads.clear();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "default_branch_unavailable"
        );
    }
    #[test]
    fn runtime_boundary_is_checked_before_any_wiki_side_effect() {
        let (_temporary, options, _runtime, mut runner) = fixture();
        let mut options = options;
        fs::remove_dir_all(&options.wiki).unwrap();
        let missing = publish(&options, None, &mut runner).unwrap_err();
        assert_eq!(missing.next_action, "investigate_failure");
        assert!(runner.calls.is_empty());
        assert!(!options.wiki.exists());

        let out_of_scope = publish(&options, Some(&options.source), &mut runner).unwrap_err();
        assert_eq!(out_of_scope.next_action, "investigate_failure");
        assert!(runner.calls.is_empty());
        assert!(!options.wiki.exists());
    }
    #[test]
    fn existing_wiki_target_and_worktree_are_checked_before_writes() {
        let (_temporary, options, runtime, mut runner) = fixture();
        runner.origin = "https://github.com/other/repo.wiki.git".into();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "wiki_target_mismatch"
        );
        assert!(!runner
            .calls
            .iter()
            .any(|args| ["push", "add", "commit", "config"].contains(&args[1].as_str())));

        let (_temporary, options, runtime, mut runner) = fixture();
        runner.status = " M Home.md".into();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "preserve_or_resolve_wiki_sidecar_changes"
        );
        assert!(!runner
            .calls
            .iter()
            .any(|args| ["push", "add", "commit", "config"].contains(&args[1].as_str())));
    }
    #[test]
    fn required_top_level_pages_are_enforced() {
        let (_temporary, options, runtime, mut runner) = fixture();
        fs::remove_file(options.wiki.join("_Footer.md")).unwrap();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "add_required_wiki_pages"
        );
    }
    #[test]
    fn prepare_digest_matches_independent_byte_stream_without_writes_or_clone() {
        let (_temporary, options, runtime, mut runner) = fixture();
        fs::write(options.wiki.join("draft.txt"), "ignored").unwrap();
        let expected = independent_digest(&options);
        let summary = publish(&options, Some(&runtime), &mut runner).unwrap();
        assert_eq!(summary["state"], "PREPARE_OK");
        assert_eq!(summary["page_count"], 3);
        assert_eq!(summary["page_set_digest"], expected);
        assert!(!runner
            .calls
            .iter()
            .any(|args| ["clone", "push", "add", "commit"].contains(&args[1].as_str())));
        assert_eq!(independent_digest(&options), expected);
    }
    #[test]
    fn reviewer_digest_mismatch_stops_before_git_mutation() {
        let (_temporary, mut options, runtime, mut runner) = fixture();
        options.digest = Some("bad".into());
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "page_set_digest_mismatch"
        );
        assert!(!runner
            .calls
            .iter()
            .any(|args| ["push", "add", "commit", "config"].contains(&args[1].as_str())));
    }
    #[test]
    fn publish_pushes_only_default_branch_and_checks_exact_head() {
        let (_temporary, mut options, runtime, mut runner) = fixture();
        runner.format_output = true;
        options.digest = Some(formatted_digest(&options));
        let summary = publish(&options, Some(&runtime), &mut runner).unwrap();
        assert_eq!(summary["state"], "PUBLISHED");
        assert_eq!(summary["local_head"], "c".repeat(40));
        assert_eq!(summary["remote_head"], "c".repeat(40));
        assert!(runner.calls.contains(&vec![
            "git".into(),
            "push".into(),
            "origin".into(),
            "HEAD:main".into()
        ]));
    }
    #[test]
    fn remote_head_mismatch_is_not_published() {
        let (_temporary, mut options, runtime, mut runner) = fixture();
        options.digest = Some(independent_digest(&options));
        runner.remote = "different\trefs/heads/main".into();
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "wiki_sidecar_head_mismatch"
        );
    }
    #[test]
    fn post_push_remote_head_mismatch_is_reported() {
        let (_temporary, mut options, runtime, mut runner) = fixture();
        runner.format_output = true;
        runner.remote_after_push = Some("different\trefs/heads/main".into());
        options.digest = Some(formatted_digest(&options));
        assert_eq!(
            publish(&options, Some(&runtime), &mut runner)
                .unwrap_err()
                .next_action,
            "retry_with_exact_default_branch_readback"
        );
        assert!(runner.calls.iter().any(|args| args[1] == "push"));
    }
    #[test]
    fn unchanged_page_set_skips_all_publication_mutations() {
        let (_temporary, mut options, runtime, mut runner) = fixture();
        options.digest = Some(independent_digest(&options));
        let summary = publish(&options, Some(&runtime), &mut runner).unwrap();
        assert_eq!(summary["state"], "NO_CHANGES");
        assert_eq!(summary["next_action"], "no_wiki_publication_needed");
        assert!(!runner
            .calls
            .iter()
            .any(|args| ["push", "add", "commit", "config"].contains(&args[1].as_str())));
    }
}
