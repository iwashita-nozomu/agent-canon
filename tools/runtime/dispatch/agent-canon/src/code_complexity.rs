// @dependency-start
// contract implementation
// responsibility Measures the compressed size of selected Git snapshot contents.
// upstream design ../../../../../documents/tools/code_complexity.md input and measurement contract
// upstream implementation git_read.rs shared Git output adapter
// @dependency-end

use agent_canon::git_read::repository_bytes;
use flate2::{write::GzEncoder, Compression};
use serde::Serialize;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const HELP: &str = "Usage: agent-canon code-complexity [--root ROOT] [--base REV] \
[--target REV] [--review] [-- PATH ...]\n\n\
Measure the gzip description length of selected committed files, including paths and modes.\n\
The target defaults to HEAD.\n\
Supply --base to compare two snapshots with the same repository-relative paths.\n\
For code review use --review with --base: inspect the committed diff without a numeric reward.\n\
Measurement output is JSON. upper_bound_bits bounds plain Kolmogorov complexity on the documented tagged machine.\n\
The delta compares description lengths; the exact shortest program is uncomputable in general.";

struct Options<'a> {
    root: PathBuf,
    base: Option<&'a str>,
    target: &'a str,
    review: bool,
    paths: &'a [String],
}

impl<'a> Options<'a> {
    fn parse(args: &'a [String]) -> Result<Self, String> {
        let mut options = Self {
            root: PathBuf::from("."),
            base: None,
            target: "HEAD",
            review: false,
            paths: &[],
        };
        let mut remaining = args.iter();
        while let Some(argument) = remaining.next() {
            let value = || format!("{argument} requires a value");
            match argument.as_str() {
                "--" => {
                    options.paths = remaining.as_slice();
                    break;
                }
                "--root" => options.root = PathBuf::from(remaining.next().ok_or_else(value)?),
                "--base" => options.base = Some(remaining.next().ok_or_else(value)?),
                "--target" => options.target = remaining.next().ok_or_else(value)?,
                "--review" => options.review = true,
                _ => return Err(format!("unexpected argument {argument:?}")),
            }
        }
        Ok(options)
    }
}

#[derive(Serialize)]
struct Snapshot {
    commit: String,
    files: u64,
    source_bytes: u64,
    gzip_bytes: u64,
    encoded_bytes: u128,
    upper_bound_bits: u128,
}

#[derive(Serialize)]
struct Delta {
    files: i128,
    source_bytes: i128,
    gzip_bytes: i128,
    bound_difference_bits: i128,
}

#[derive(Serialize)]
struct Report<'a> {
    schema: &'static str,
    method: &'static str,
    bound_machine: &'static str,
    code_quality: &'static str,
    paths: &'a [String],
    target: Snapshot,
    base: Option<Snapshot>,
    delta: Option<Delta>,
}

struct TreeFile<'a> {
    executable: bool,
    object: &'a [u8],
    path: &'a [u8],
}

#[derive(Default)]
struct ByteCount(u64);

impl Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len() as u64;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn git_stdout(root: &Path, args: &[String]) -> Result<String, String> {
    let bytes = repository_bytes(root, &args.iter().map(String::as_str).collect::<Vec<_>>())?;
    String::from_utf8(bytes).map_err(|error| format!("Git stdout is not UTF-8: {error}"))
}

fn resolve_commit(root: &Path, revision: &str) -> Result<String, String> {
    git_stdout(
        root,
        &[
            "--no-replace-objects".into(),
            "rev-parse".into(),
            "--verify".into(),
            "--end-of-options".into(),
            format!("{revision}^{{commit}}"),
        ],
    )
    .map(|commit| commit.trim().to_owned())
}

fn measure(root: &Path, revision: &str, paths: &[String]) -> Result<Snapshot, String> {
    let commit = resolve_commit(root, revision)?;
    let mut args = vec![
        "--no-replace-objects".into(),
        "--literal-pathspecs".into(),
        "ls-tree".into(),
        "-rz".into(),
        "--full-tree".into(),
        commit.clone(),
        "--".into(),
    ];
    args.extend_from_slice(paths);
    let entries = repository_bytes(root, &args.iter().map(String::as_str).collect::<Vec<_>>())?;
    let files = entries.split(|&byte| byte == 0).filter_map(|entry| {
        let (executable, metadata) = if let Some(metadata) = entry.strip_prefix(b"100644 blob ") {
            (false, metadata)
        } else {
            (true, entry.strip_prefix(b"100755 blob ")?)
        };
        let tab = metadata.iter().position(|&byte| byte == b'\t')?;
        Some(TreeFile {
            executable,
            object: &metadata[..tab],
            path: &metadata[tab + 1..],
        })
    });

    let mut child = Command::new("git")
        .args(["--no-replace-objects", "cat-file", "--batch"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("unable to start git cat-file: {error}"))?;
    let stdin = child.stdin.take().expect("piped child stdin");
    let stdout = child.stdout.take().expect("piped child stdout");
    let result = compress_tree(commit, stdin, BufReader::new(stdout), files);
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait();
    let snapshot = result.map_err(|error| error.to_string())?;
    if !status.map_err(|error| error.to_string())?.success() {
        return Err("git cat-file failed".into());
    }
    Ok(snapshot)
}

fn compress_tree<'a>(
    commit: String,
    mut requests: impl Write,
    mut responses: impl BufRead,
    tree: impl Iterator<Item = TreeFile<'a>>,
) -> io::Result<Snapshot> {
    let mut encoder = GzEncoder::new(ByteCount::default(), Compression::new(6));
    let mut header = String::new();
    let mut files = 0;
    let mut source_bytes = 0;
    let mut encoded_bytes = 0u128;
    for file in tree {
        requests.write_all(file.object)?;
        requests.write_all(b"\n")?;
        header.clear();
        responses.read_line(&mut header)?;
        // The batch response is "<object> blob <size>\n", followed by <size> bytes and a newline.
        let size = header
            .split_ascii_whitespace()
            .nth(2)
            .and_then(|size| size.parse::<u64>().ok())
            .ok_or_else(|| {
                io::Error::other(format!(
                    "cannot read Git blob for {:?}: {header:?}",
                    String::from_utf8_lossy(file.path)
                ))
            })?;
        encoder.write_all(&(file.path.len() as u64).to_le_bytes())?;
        encoder.write_all(file.path)?;
        encoder.write_all(&[u8::from(file.executable)])?;
        encoder.write_all(&size.to_le_bytes())?;
        let copied = io::copy(&mut responses.by_ref().take(size), &mut encoder)?;
        let mut delimiter = [0];
        responses.read_exact(&mut delimiter)?;
        if copied != size || delimiter[0] != b'\n' {
            return Err(io::Error::other(format!(
                "invalid Git blob frame for {:?}",
                String::from_utf8_lossy(file.path)
            )));
        }
        source_bytes += size;
        // Two u64 lengths and one mode byte frame each path and blob.
        encoded_bytes += 17 + file.path.len() as u128 + u128::from(size);
        files += 1;
    }
    let gzip_bytes = encoder.finish()?.0;
    let upper_bound_bits = (1 + 8 * encoded_bytes).min(2 + 8 * u128::from(gzip_bytes));
    Ok(Snapshot {
        commit,
        files,
        source_bytes,
        gzip_bytes,
        encoded_bytes,
        upper_bound_bits,
    })
}

fn report(options: Options<'_>) -> Result<Report<'_>, String> {
    let target = measure(&options.root, options.target, options.paths)?;
    let base = options
        .base
        .map(|revision| measure(&options.root, revision, options.paths))
        .transpose()?;
    let delta = base.as_ref().map(|base| Delta {
        files: i128::from(target.files) - i128::from(base.files),
        source_bytes: i128::from(target.source_bytes) - i128::from(base.source_bytes),
        gzip_bytes: i128::from(target.gzip_bytes) - i128::from(base.gzip_bytes),
        bound_difference_bits: target.upper_bound_bits as i128 - base.upper_bound_bits as i128,
    });
    Ok(Report {
        schema: "agent_canon.code_complexity.v2",
        method: "gzip-level-6-git-file-tree-v2",
        bound_machine: "plain-literal-gzip-universal-v1",
        code_quality: "unassessed",
        paths: options.paths,
        target,
        base,
        delta,
    })
}

fn show_review(options: &Options<'_>) -> Result<(), String> {
    let base = options.base.ok_or("--review requires --base")?;
    let base = resolve_commit(&options.root, base)?;
    let target = resolve_commit(&options.root, options.target)?;
    let to_root = git_stdout(&options.root, &["rev-parse".into(), "--show-cdup".into()])?;
    writeln!(
        io::stdout().lock(),
        "Source diff: {base} -> {target}\nReview names and units, control flow, and caller obligations against the required behavior."
    )
    .map_err(|error| error.to_string())?;
    let status = Command::new("git")
        .current_dir(options.root.join(to_root.trim_end()))
        .args([
            "--no-pager",
            "--no-replace-objects",
            "--literal-pathspecs",
            "diff",
            "--patch",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--no-relative",
            "--ignore-submodules=none",
            &base,
            &target,
            "--",
        ])
        .args(options.paths)
        .status()
        .map_err(|error| error.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("git diff failed: {status}"))
    }
}

pub fn run(args: &[String]) -> i32 {
    if matches!(args, [arg] if matches!(arg.as_str(), "--help" | "-h")) {
        println!("{HELP}");
        return 0;
    }
    let result = Options::parse(args).and_then(|options| {
        if options.review {
            return show_review(&options);
        }
        let report = report(options)?;
        let mut stdout = io::stdout().lock();
        serde_json::to_writer_pretty(&mut stdout, &report).map_err(|error| error.to_string())?;
        writeln!(stdout).map_err(|error| error.to_string())
    });
    if let Err(error) = result {
        eprintln!("code-complexity: {error}");
        return 2;
    }
    0
}
