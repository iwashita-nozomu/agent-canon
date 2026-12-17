// @dependency-start
// contract implementation
// responsibility Connects explicitly selected RDF/OWL claims and read-only ontology previews to a pinned external engine and independently built Lean checkers.
// upstream design ../../../../../documents/tools/formal_proof.md owns the operator and status contract
// upstream design ../../../../../agents/skills/formal-proof-workflow.md owns formal claim evidence boundaries
// upstream environment ../../../../../agent-canon-environment.toml pins the optional provider source and toolchain
// upstream implementation ../../../../../tools/runtime/dispatch/agent-canon/src/formal_proof.rs owns the formal-proof CLI extension point
// downstream implementation ../../../../../tools/runtime/dispatch/agent-canon/src/lib.rs exports the provider module
// downstream implementation ../../../../../tools/runtime/dispatch/agent-canon/src/main.rs routes the formal-proof CLI selector
// @dependency-end

//! Optional Open Ontologies provider for structured RDF claim verification.
//!
//! The provider is fetched at a fixed source revision into an external runtime
//! and built locally. The engine is treated as an untrusted producer; its
//! certificates are checked by the separately built Lean executables before a
//! checked result is returned.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};

const UPSTREAM_REVISION: &str = "2ecb50c2ca7e99778d767251ec8ca64146c1669f";
const UPSTREAM_REMOTE: &str = "https://github.com/fabio-rovai/open-ontologies.git";
const UPSTREAM_OWNER_REPO: &str = "fabio-rovai/open-ontologies";
const UPSTREAM_VERSION: &str = "2.1.0";
const LEAN_TOOLCHAIN: &str = "leanprover/lean4:v4.33.1";
const UPSTREAM_CARGO_LOCK_SHA256: &str =
    "418bae077b373c27c5f09208d13072b4c1b6a2ac085306582ac69f2607c5c4a1";
const LEAN_TOOLCHAIN_FILE_SHA256: &str =
    "3aac669c7a910ec2389f4e4f921b605adf6ebf2d1e0c9b9cd0be4d33f3f5db71";
const ENVIRONMENT_MANIFEST: &str = include_str!("../../../../../agent-canon-environment.toml");
const HELP: &str = "Usage:\n  agent-canon formal-proof ontology prepare --runtime-root PATH\n  agent-canon formal-proof ontology verify --runtime-root PATH --out-dir PATH --source RDF --projection RDF --goals RDF [--provider-root PATH] [--profile rdfs|owl-rl|owl-rl-ext] [--rules TSV]\n  agent-canon formal-proof ontology preview --runtime-root PATH --out-dir PATH --base RDF --proposed RDF --mode delta|replacement [--provider-root PATH]\n\nOpen Ontologies is an optional, local provider for explicitly selected RDF/OWL\nclaims. All output and temporary stores must be outside the AgentCanon checkout.\n";

#[derive(Debug)]
enum Action {
    Help,
    Prepare { runtime_root: PathBuf },
    Verify(VerifyOptions),
    Preview(PreviewOptions),
}

#[derive(Debug)]
struct VerifyOptions {
    runtime_root: PathBuf,
    provider_root: Option<PathBuf>,
    out_dir: PathBuf,
    source: PathBuf,
    projection: PathBuf,
    goals: PathBuf,
    profile: String,
    rules: Option<PathBuf>,
}

#[derive(Debug)]
struct PreviewOptions {
    runtime_root: PathBuf,
    provider_root: Option<PathBuf>,
    out_dir: PathBuf,
    base: PathBuf,
    proposed: PathBuf,
    mode: String,
}

struct Provider {
    root: PathBuf,
    engine: PathBuf,
    oo_cert: PathBuf,
    oo_horn: PathBuf,
    cargo_version: String,
    rustc_version: String,
    lean_version: String,
    lake_version: String,
    engine_sha256: String,
    oo_cert_sha256: String,
    oo_horn_sha256: String,
}

fn repo_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .ok_or_else(|| "cannot locate the AgentCanon checkout root".to_owned())
        .and_then(|path| {
            path.canonicalize()
                .map_err(|error| format!("cannot resolve AgentCanon checkout root: {error}"))
        })
}

fn absolute_from_current(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        std::env::current_dir()
            .map(|current| current.join(path))
            .map_err(|error| format!("cannot resolve current directory: {error}"))
    }
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut output = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = output.pop();
            }
            other => output.push(other.as_os_str()),
        }
    }
    output
}

fn ensure_outside_checkout(path: &Path, create: bool) -> Result<PathBuf, String> {
    let checkout = repo_root()?;
    let absolute = lexical_normalize(&absolute_from_current(path)?);
    if absolute.starts_with(&checkout) {
        return Err(format!(
            "path {} is inside the AgentCanon checkout; use an external runtime path",
            absolute.display()
        ));
    }
    if create {
        fs::create_dir_all(&absolute)
            .map_err(|error| format!("cannot create {}: {error}", absolute.display()))?;
    }
    let resolved = absolute
        .canonicalize()
        .map_err(|error| format!("cannot resolve {}: {error}", absolute.display()))?;
    if resolved.starts_with(&checkout) {
        return Err(format!(
            "path {} resolves inside the AgentCanon checkout; use an external runtime path",
            resolved.display()
        ));
    }
    Ok(resolved)
}

fn resolve_new_out_dir(runtime_root: &Path, request: &Path) -> Result<PathBuf, String> {
    let candidate = if request.is_absolute() {
        lexical_normalize(request)
    } else {
        lexical_normalize(&runtime_root.join(request))
    };
    if !candidate.starts_with(runtime_root) || candidate == runtime_root {
        return Err(format!(
            "--out-dir must be a new child of --runtime-root {}",
            runtime_root.display()
        ));
    }
    if candidate.exists() {
        return Err(format!("--out-dir already exists: {}", candidate.display()));
    }
    let parent = candidate
        .parent()
        .ok_or_else(|| "--out-dir has no parent".to_owned())?;
    let parent = ensure_outside_checkout(parent, true)?;
    if !parent.starts_with(runtime_root) {
        return Err("--out-dir parent resolves outside --runtime-root".into());
    }
    let leaf = candidate
        .file_name()
        .ok_or_else(|| "--out-dir has no final path component".to_owned())?;
    let resolved = parent.join(leaf);
    fs::create_dir(&resolved)
        .map_err(|error| format!("cannot create --out-dir {}: {error}", resolved.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&resolved, fs::Permissions::from_mode(0o700)).map_err(|error| {
            format!(
                "cannot restrict --out-dir permissions for {}: {error}",
                resolved.display()
            )
        })?;
    }
    let resolved = resolved
        .canonicalize()
        .map_err(|error| format!("cannot resolve --out-dir: {error}"))?;
    if !resolved.starts_with(runtime_root) {
        return Err("--out-dir resolves outside --runtime-root".into());
    }
    Ok(resolved)
}

fn read_file(path: &Path, label: &str) -> Result<Vec<u8>, String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("cannot resolve {label} {}: {error}", path.display()))?;
    let metadata = fs::metadata(&resolved)
        .map_err(|error| format!("cannot inspect {label} {}: {error}", resolved.display()))?;
    if !metadata.is_file() {
        return Err(format!(
            "{label} is not a regular file: {}",
            resolved.display()
        ));
    }
    fs::read(&resolved)
        .map_err(|error| format!("cannot read {label} {}: {error}", resolved.display()))
}

fn canonical_input(path: &Path, label: &str) -> Result<PathBuf, String> {
    let resolved = path
        .canonicalize()
        .map_err(|error| format!("cannot resolve {label} {}: {error}", path.display()))?;
    if !resolved.is_file() {
        return Err(format!("{label} is not a file: {}", resolved.display()));
    }
    Ok(resolved)
}

fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha256_file(path: &Path) -> Result<String, String> {
    read_file(path, "artifact").map(|bytes| sha256(&bytes))
}

fn command_output(program: &OsStr, args: &[&OsStr], cwd: &Path) -> Result<Output, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|error| format!("cannot start {}: {error}", program.to_string_lossy()))?;
    Ok(output)
}

fn checked_command(program: &OsStr, args: &[&OsStr], cwd: &Path) -> Result<String, String> {
    let output = command_output(program, args, cwd)?;
    if !output.status.success() {
        return Err(format!(
            "{} failed with {}: {}",
            program.to_string_lossy(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn git_output(root: &Path, args: &[&OsStr]) -> Result<String, String> {
    let mut full = vec![OsStr::new("-C"), root.as_os_str()];
    full.extend_from_slice(args);
    checked_command(OsStr::new("git"), &full, root)
}

fn normalized_remote(raw: &str) -> Option<String> {
    let without_scheme = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .or_else(|| raw.strip_prefix("ssh://git@"))
        .or_else(|| raw.strip_prefix("git@"))?;
    let without_git = without_scheme
        .strip_suffix(".git")
        .unwrap_or(without_scheme);
    let host_path = without_git.replace(':', "/");
    let mut parts = host_path.split('/');
    let host = parts.next()?.to_ascii_lowercase();
    let owner = parts.next()?.to_ascii_lowercase();
    let repository = parts.next()?.to_ascii_lowercase();
    if parts.next().is_some() || host != "github.com" {
        return None;
    }
    Some(format!("{owner}/{repository}"))
}

fn validate_dependency_registration() -> Result<(), String> {
    let document = ENVIRONMENT_MANIFEST
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| format!("cannot parse AgentCanon environment manifest: {error}"))?;
    let provider = document
        .get("external_provider")
        .and_then(toml_edit::Item::as_table)
        .and_then(|table| table.get("open_ontologies"))
        .and_then(toml_edit::Item::as_table)
        .ok_or_else(|| {
            "environment manifest is missing external_provider.open_ontologies".to_owned()
        })?;
    let expected = [
        ("owner", "formal-proof"),
        ("activation", "explicit_formal_proof_ontology_command"),
        (
            "repository",
            "https://github.com/fabio-rovai/open-ontologies",
        ),
        ("source_revision", UPSTREAM_REVISION),
        ("cargo_lock_sha256", UPSTREAM_CARGO_LOCK_SHA256),
        ("version", UPSTREAM_VERSION),
        ("license", "MIT"),
        ("lean_toolchain", LEAN_TOOLCHAIN),
        ("lean_toolchain_file_sha256", LEAN_TOOLCHAIN_FILE_SHA256),
        (
            "engine_build_command",
            "cargo build --locked --release --bin open-ontologies",
        ),
        (
            "checker_build_command",
            "cd lean && lake build oo-cert oo-horn",
        ),
        (
            "agent_canon_image_install_policy",
            "not installed in the shared image; the provider is fetched and built only when explicitly selected",
        ),
    ];
    for (key, expected_value) in expected {
        if provider.get(key).and_then(toml_edit::Item::as_str) != Some(expected_value) {
            return Err(format!(
                "environment provider registration field {key:?} does not match the implementation pin"
            ));
        }
    }
    let binaries = provider
        .get("required_binaries")
        .and_then(toml_edit::Item::as_array)
        .ok_or_else(|| "environment provider registration is missing required_binaries".to_owned())?
        .iter()
        .filter_map(toml_edit::Value::as_str)
        .collect::<Vec<_>>();
    if binaries != vec!["git", "cargo", "rustc", "lean", "lake"] {
        return Err(
            "environment provider required_binaries do not match the implementation".into(),
        );
    }
    let native_build_requirements = provider
        .get("native_build_requirements")
        .and_then(toml_edit::Item::as_array)
        .ok_or_else(|| {
            "environment provider registration is missing native_build_requirements".to_owned()
        })?
        .iter()
        .filter_map(toml_edit::Value::as_str)
        .collect::<Vec<_>>();
    if native_build_requirements
        != vec![
            "OpenSSL development headers and libraries",
            "libclang shared library",
        ]
    {
        return Err(
            "environment provider native build requirements do not match the implementation".into(),
        );
    }
    Ok(())
}

fn validate_source(root: &Path) -> Result<(), String> {
    validate_dependency_registration()?;
    let resolved = root
        .canonicalize()
        .map_err(|error| format!("cannot resolve provider source {}: {error}", root.display()))?;
    if resolved.starts_with(repo_root()?) {
        return Err("provider source must be outside the AgentCanon checkout".into());
    }
    let remote = git_output(
        &resolved,
        &[
            OsStr::new("remote"),
            OsStr::new("get-url"),
            OsStr::new("origin"),
        ],
    )?;
    if normalized_remote(&remote).as_deref() != Some(UPSTREAM_OWNER_REPO) {
        return Err(format!(
            "provider origin must resolve to {UPSTREAM_OWNER_REPO}, got {remote:?}"
        ));
    }
    let revision = git_output(&resolved, &[OsStr::new("rev-parse"), OsStr::new("HEAD")])?;
    if revision != UPSTREAM_REVISION {
        return Err(format!(
            "provider source revision must be {UPSTREAM_REVISION}, got {revision}"
        ));
    }
    let status = git_output(
        &resolved,
        &[
            OsStr::new("status"),
            OsStr::new("--porcelain"),
            OsStr::new("--untracked-files=all"),
        ],
    )?;
    if !status.is_empty() {
        return Err(format!(
            "provider source checkout is dirty; refusing to build from it: {}",
            status.lines().take(8).collect::<Vec<_>>().join("; ")
        ));
    }
    let manifest = fs::read_to_string(resolved.join("Cargo.toml"))
        .map_err(|error| format!("cannot read upstream Cargo.toml: {error}"))?;
    if !manifest
        .lines()
        .any(|line| line.trim() == format!("version = \"{UPSTREAM_VERSION}\""))
        || !manifest
            .lines()
            .any(|line| line.trim() == "license = \"MIT\"")
    {
        return Err(
            "upstream package version or MIT license does not match the recorded source".into(),
        );
    }
    let toolchain = fs::read_to_string(resolved.join("lean/lean-toolchain"))
        .map_err(|error| format!("cannot read pinned Lean toolchain: {error}"))?;
    if toolchain.trim() != LEAN_TOOLCHAIN {
        return Err(format!(
            "expected Lean toolchain {LEAN_TOOLCHAIN}, got {:?}",
            toolchain.trim()
        ));
    }
    if sha256_file(&resolved.join("Cargo.lock"))? != UPSTREAM_CARGO_LOCK_SHA256 {
        return Err("provider Cargo.lock digest does not match the registered pin".into());
    }
    if sha256_file(&resolved.join("lean/lean-toolchain"))? != LEAN_TOOLCHAIN_FILE_SHA256 {
        return Err("provider Lean toolchain file digest does not match the registered pin".into());
    }
    Ok(())
}

fn provider_root(runtime_root: &Path, requested: Option<&Path>) -> PathBuf {
    requested.map_or_else(
        || runtime_root.join("providers/open-ontologies"),
        Path::to_path_buf,
    )
}

fn prepare_provider(runtime_request: &Path) -> Result<Value, String> {
    let runtime_root = ensure_outside_checkout(runtime_request, true)?;
    let providers = runtime_root.join("providers");
    let providers = ensure_outside_checkout(&providers, true)?;
    let target = providers.join("open-ontologies");
    if target.exists() {
        validate_source(&target)?;
        return Ok(json!({
            "status": "provider_ready",
            "provider": UPSTREAM_OWNER_REPO,
            "source_revision": UPSTREAM_REVISION,
            "version": UPSTREAM_VERSION,
            "license": "MIT",
            "lean_toolchain": LEAN_TOOLCHAIN,
            "source_path": target,
        }));
    }
    let staging = providers.join(format!("open-ontologies.fetch-{}", std::process::id()));
    if staging.exists() {
        return Err(format!(
            "provider staging path already exists; inspect and remove it manually: {}",
            staging.display()
        ));
    }
    let clone_args = [
        OsStr::new("clone"),
        OsStr::new("--filter=blob:none"),
        OsStr::new("--no-checkout"),
        OsStr::new(UPSTREAM_REMOTE),
        staging.as_os_str(),
    ];
    let clone = command_output(OsStr::new("git"), &clone_args, &runtime_root)?;
    if !clone.status.success() {
        return Err(format!(
            "provider fetch failed; partial checkout, if any, remains at {}: {}",
            staging.display(),
            String::from_utf8_lossy(&clone.stderr).trim()
        ));
    }
    let checkout_args = [
        OsStr::new("-C"),
        staging.as_os_str(),
        OsStr::new("checkout"),
        OsStr::new("--detach"),
        OsStr::new(UPSTREAM_REVISION),
    ];
    let checkout = command_output(OsStr::new("git"), &checkout_args, &runtime_root)?;
    if !checkout.status.success() {
        return Err(format!(
            "provider checkout failed; partial checkout remains at {}: {}",
            staging.display(),
            String::from_utf8_lossy(&checkout.stderr).trim()
        ));
    }
    validate_source(&staging)?;
    fs::rename(&staging, &target).map_err(|error| {
        format!(
            "cannot install provider source at {}: {error}",
            target.display()
        )
    })?;
    Ok(json!({
        "status": "provider_ready",
        "provider": UPSTREAM_OWNER_REPO,
        "source_revision": UPSTREAM_REVISION,
        "version": UPSTREAM_VERSION,
        "license": "MIT",
        "lean_toolchain": LEAN_TOOLCHAIN,
        "cargo_lock_sha256": UPSTREAM_CARGO_LOCK_SHA256,
        "lean_toolchain_file_sha256": LEAN_TOOLCHAIN_FILE_SHA256,
        "source_path": target,
    }))
}

fn build_provider(root: &Path, runtime_root: &Path) -> Result<Provider, String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("cannot resolve provider source: {error}"))?;
    validate_source(&root)?;
    let target_dir =
        ensure_outside_checkout(&runtime_root.join("provider-build/open-ontologies"), true)?;
    if !target_dir.starts_with(runtime_root) {
        return Err("provider build directory resolves outside --runtime-root".into());
    }
    let manifest = root.join("Cargo.toml");
    let target_dir_string = target_dir.to_string_lossy().into_owned();
    let manifest_string = manifest.to_string_lossy().into_owned();
    let cargo_args = [
        "build",
        "--locked",
        "--release",
        "--bin",
        "open-ontologies",
        "--manifest-path",
        manifest_string.as_str(),
        "--target-dir",
        target_dir_string.as_str(),
    ];
    let cargo = Command::new("cargo")
        .args(cargo_args)
        .current_dir(&root)
        .output()
        .map_err(|error| format!("cannot start cargo for the pinned engine: {error}"))?;
    if !cargo.status.success() {
        return Err(format!(
            "pinned Open Ontologies engine build failed (no claim was checked): {}",
            String::from_utf8_lossy(&cargo.stderr).trim()
        ));
    }
    let cargo_version = checked_command(OsStr::new("cargo"), &[OsStr::new("--version")], &root)?;
    let rustc_version = checked_command(OsStr::new("rustc"), &[OsStr::new("--version")], &root)?;

    let lean_root = root.join("lean");
    let lean_version = checked_command(OsStr::new("lean"), &[OsStr::new("--version")], &lean_root)?;
    let lake_version = checked_command(OsStr::new("lake"), &[OsStr::new("--version")], &lean_root)?;
    if !lean_version.contains("4.33.1") || !lake_version.contains("4.33.1") {
        return Err(format!(
            "Lean/Lake must resolve the pinned 4.33.1 toolchain; got lean={lean_version:?}, lake={lake_version:?}"
        ));
    }
    let lake = Command::new("lake")
        .args(["build", "oo-cert", "oo-horn"])
        .current_dir(&lean_root)
        .output()
        .map_err(|error| format!("cannot start Lake for the pinned checkers: {error}"))?;
    if !lake.status.success() {
        return Err(format!(
            "pinned Lean checker build failed (no claim was checked): {}",
            String::from_utf8_lossy(&lake.stderr).trim()
        ));
    }

    validate_source(&root)?;
    let engine = target_dir.join("release/open-ontologies");
    let oo_cert = lean_root.join(".lake/build/bin/oo-cert");
    let oo_horn = lean_root.join(".lake/build/bin/oo-horn");
    let engine_sha256 = sha256_file(&engine)?;
    let oo_cert_sha256 = sha256_file(&oo_cert)?;
    let oo_horn_sha256 = sha256_file(&oo_horn)?;
    Ok(Provider {
        root,
        engine,
        oo_cert,
        oo_horn,
        cargo_version,
        rustc_version,
        lean_version,
        lake_version,
        engine_sha256,
        oo_cert_sha256,
        oo_horn_sha256,
    })
}

fn input_digest(path: &Path, label: &str) -> Result<String, String> {
    read_file(path, label).map(|bytes| sha256(&bytes))
}

fn utf8_path(path: &Path, label: &str) -> Result<String, String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{label} path is not valid UTF-8"))
}

fn create_batch_command(name: &str, args: &[String]) -> Value {
    json!({ "command": name, "args": args })
}

fn run_batch(
    provider: &Provider,
    data_dir: &Path,
    commands: &[Value],
    tmp_dir: &Path,
) -> Result<(Output, String, u32), String> {
    fs::create_dir_all(data_dir)
        .map_err(|error| format!("cannot create isolated provider store: {error}"))?;
    fs::create_dir_all(tmp_dir)
        .map_err(|error| format!("cannot create provider temporary directory: {error}"))?;
    let body = serde_json::to_vec(commands)
        .map_err(|error| format!("cannot serialize provider command: {error}"))?;
    let mut command = Command::new(&provider.engine);
    command
        .args(["--no-connect", "--data-dir"])
        .arg(data_dir)
        .args(["batch", "--bail", "-"])
        .current_dir(&provider.root)
        .env("TMPDIR", tmp_dir)
        .env_remove("OO_CERT")
        .env_remove("OO_HORN")
        .env_remove("OO_FOLMODEL")
        .env_remove("OPEN_ONTOLOGIES_ONTOLOGY_DIRS")
        .env_remove("OPEN_ONTOLOGIES_STORAGE_MODE")
        .env_remove("OPEN_ONTOLOGIES_TOOL_PROFILE")
        .env_remove("OPEN_ONTOLOGIES_TOKEN")
        .env_remove("OPEN_ONTOLOGIES_EMBEDDINGS_API_KEY")
        .env_remove("OPENAI_API_KEY")
        .env_remove("GOVERNANCE_WEBHOOK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot start pinned Open Ontologies engine: {error}"))?;
    let child_pid = child.id();
    use std::io::Write;
    child
        .stdin
        .as_mut()
        .ok_or_else(|| "provider stdin was not available".to_owned())?
        .write_all(&body)
        .map_err(|error| format!("cannot send provider command: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot read provider result: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    Ok((output, stdout, child_pid))
}

fn parse_stream_values(bytes: &[u8]) -> Vec<Value> {
    let mut values = Vec::new();
    for (start, byte) in bytes.iter().enumerate() {
        if !matches!(byte, b'{' | b'[') {
            continue;
        }
        let mut stream = serde_json::Deserializer::from_slice(&bytes[start..]).into_iter::<Value>();
        if let Some(Ok(value)) = stream.next() {
            values.push(value);
        }
    }
    values
}

fn find_provider_value(value: &Value, predicate: &impl Fn(&Value) -> bool) -> Option<Value> {
    if predicate(value) {
        return Some(value.clone());
    }
    match value {
        Value::Object(object) => object
            .values()
            .rev()
            .find_map(|value| find_provider_value(value, predicate)),
        Value::Array(items) => items
            .iter()
            .rev()
            .find_map(|value| find_provider_value(value, predicate)),
        Value::String(raw) => serde_json::from_str::<Value>(raw)
            .ok()
            .and_then(|nested| find_provider_value(&nested, predicate)),
        _ => None,
    }
}

fn extract_preservation(stdout: &str) -> Result<Value, String> {
    for value in parse_stream_values(stdout.as_bytes()).into_iter().rev() {
        if let Some(result) = find_provider_value(&value, &|item| {
            item.get("format").and_then(Value::as_str) == Some("oo-preserve/1")
        }) {
            return Ok(result);
        }
    }
    Err(format!(
        "provider did not return an oo-preserve/1 report: {}",
        stdout.lines().last().unwrap_or("<empty output>")
    ))
}

fn extract_plan(stdout: &str) -> Result<Value, String> {
    for value in parse_stream_values(stdout.as_bytes()).into_iter().rev() {
        if let Some(result) = find_provider_value(&value, &|item| {
            item.get("conservativity").is_some() && item.get("risk_score").is_some()
        }) {
            return Ok(result);
        }
    }
    Err(format!(
        "provider did not return a plan with a conservativity block: {}",
        stdout.lines().last().unwrap_or("<empty output>")
    ))
}

#[derive(Debug)]
struct CheckerEvidence {
    theorem: String,
    subject_sha256: String,
    command: String,
    stdout: Value,
}

fn framed_subject(paths: &[&Path]) -> Result<String, String> {
    let mut hash = Sha256::new();
    hash.update(b"oo-checker-subject/1\n");
    hash.update((paths.len() as u64).to_le_bytes());
    for path in paths {
        let name = path
            .file_name()
            .ok_or_else(|| format!("checker input has no filename: {}", path.display()))?
            .to_string_lossy();
        let bytes = read_file(path, "certificate input")?;
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(&bytes);
    }
    let digest = hash.finalize();
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn check_files(
    checker: &Path,
    rules: Option<&Path>,
    asserted: &Path,
    derivation: &Path,
    expected_hash: &str,
) -> Result<CheckerEvidence, String> {
    let mut inputs = Vec::new();
    let mut command = Command::new(checker);
    command
        .env_remove("OO_CERT")
        .env_remove("OO_HORN")
        .env_remove("OO_FOLMODEL");
    if let Some(rules_path) = rules {
        command.arg("check").arg(rules_path);
        inputs.push(rules_path);
    }
    command.arg(asserted).arg(derivation);
    inputs.extend([asserted, derivation]);
    let subject_before = framed_subject(&inputs)?;
    let checker_before = sha256_file(checker)?;
    if checker_before != expected_hash {
        return Err("pinned checker binary changed before execution".into());
    }
    let output = command
        .output()
        .map_err(|error| format!("cannot execute pinned Lean checker: {error}"))?;
    let subject_after = framed_subject(&inputs)?;
    let checker_after = sha256_file(checker)?;
    if subject_before != subject_after {
        return Err("certificate inputs changed while the checker was running".into());
    }
    if checker_before != checker_after {
        return Err("pinned checker binary changed while it was running".into());
    }
    let report: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("Lean checker emitted invalid JSON: {error}"))?;
    if !output.status.success() || report.get("ok") != Some(&Value::Bool(true)) {
        return Err(format!(
            "Lean checker did not accept the certificate ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stdout).trim()
        ));
    }
    let theorem = report
        .get("theorem")
        .and_then(Value::as_str)
        .ok_or_else(|| "Lean checker accepted without naming its theorem".to_owned())?;
    let expected_theorem = if rules.is_some() {
        "OOCert.horn_certificate_sound"
    } else {
        "OOCert.certificate_sound"
    };
    if theorem != expected_theorem {
        return Err(format!(
            "Lean checker named unexpected theorem {theorem:?}; expected {expected_theorem:?}"
        ));
    }
    Ok(CheckerEvidence {
        theorem: theorem.to_owned(),
        subject_sha256: subject_before,
        command: if rules.is_some() {
            "oo-horn check rules.tsv asserted.tsv horn.tsv".into()
        } else {
            "oo-cert asserted.tsv derivations.tsv".into()
        },
        stdout: report,
    })
}

fn certificate_paths(
    root: &Path,
    supplied_rules: bool,
) -> Result<(PathBuf, PathBuf, Option<PathBuf>), String> {
    let asserted = root.join("asserted.tsv");
    let (derivation_name, rules) = if supplied_rules {
        ("horn.tsv", Some(root.join("rules.tsv")))
    } else {
        ("derivations.tsv", None)
    };
    let derivation = root.join(derivation_name);
    if !asserted.is_file()
        || !derivation.is_file()
        || rules.as_ref().is_some_and(|path| !path.is_file())
    {
        return Err(format!(
            "provider did not write a complete certificate under {}",
            root.display()
        ));
    }
    Ok((asserted, derivation, rules))
}

fn check_full_certificate(
    provider: &Provider,
    root: &Path,
    supplied_rules: bool,
) -> Result<CheckerEvidence, String> {
    let (asserted, derivation, rules) = certificate_paths(root, supplied_rules)?;
    let (checker, expected_hash) = if supplied_rules {
        (&provider.oo_horn, provider.oo_horn_sha256.as_str())
    } else {
        (&provider.oo_cert, provider.oo_cert_sha256.as_str())
    };
    check_files(
        checker,
        rules.as_deref(),
        &asserted,
        &derivation,
        expected_hash,
    )
}

fn safe_goal_id(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn asserted_contains(path: &Path, claim: &str) -> Result<bool, String> {
    let bytes = read_file(path, "asserted triples")?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|error| format!("asserted certificate is not UTF-8: {error}"))?;
    Ok(text.lines().any(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        fields.len() == 3 && fields.join(" ") == claim
    }))
}

fn derived_contains(path: &Path, supplied_rules: bool, claim: &str) -> Result<bool, String> {
    let bytes = read_file(path, "derivation certificate")?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|error| format!("derivation certificate is not UTF-8: {error}"))?;
    for line in text.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let conclusion = if supplied_rules {
            let Some(bind_count) = fields.get(1).and_then(|value| value.parse::<usize>().ok())
            else {
                return Err("supplied-rule certificate has an invalid binding count".into());
            };
            let start = 2usize
                .checked_add(bind_count.checked_mul(2).ok_or("binding count overflow")?)
                .ok_or("binding offset overflow")?;
            start.checked_add(3).and_then(|end| fields.get(start..end))
        } else {
            fields.get(1..4)
        };
        if conclusion.is_some_and(|fields| fields.len() == 3 && fields.join(" ") == claim) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn membership_contains(
    root: &Path,
    supplied_rules: bool,
    membership: &str,
    claim: &str,
) -> Result<bool, String> {
    let (asserted, derivation, _) = certificate_paths(root, supplied_rules)?;
    match membership {
        "asserted" => asserted_contains(&asserted, claim),
        "derived" => derived_contains(&derivation, supplied_rules, claim),
        "not_derivable" => {
            if asserted_contains(&asserted, claim)?
                || derived_contains(&derivation, supplied_rules, claim)?
            {
                return Err(format!(
                    "provider marked claim {claim:?} not derivable, but its certificate contains it"
                ));
            }
            Ok(false)
        }
        other => Err(format!("provider returned unknown membership {other:?}")),
    }
}

fn check_goal_certificate(
    provider: &Provider,
    preserve_root: &Path,
    projection_root: &Path,
    id: &str,
    supplied_rules: bool,
) -> Result<CheckerEvidence, String> {
    if !safe_goal_id(id) {
        return Err(format!("provider returned an unsafe goal id {id:?}"));
    }
    let goal_dir = preserve_root.join("goals").join(id);
    let goal_dir = goal_dir
        .canonicalize()
        .map_err(|error| format!("cannot resolve goal certificate directory: {error}"))?;
    if !goal_dir.starts_with(preserve_root) {
        return Err(
            "goal certificate directory resolves outside the requested artifact root".into(),
        );
    }
    let asserted = projection_root.join("asserted.tsv");
    let derivation = goal_dir.join(if supplied_rules {
        "horn.tsv"
    } else {
        "derivations.tsv"
    });
    let rules = supplied_rules.then(|| projection_root.join("rules.tsv"));
    let (checker, expected_hash) = if supplied_rules {
        (&provider.oo_horn, provider.oo_horn_sha256.as_str())
    } else {
        (&provider.oo_cert, provider.oo_cert_sha256.as_str())
    };
    check_files(
        checker,
        rules.as_deref(),
        &asserted,
        &derivation,
        expected_hash,
    )
}

fn provider_provenance(provider: &Provider) -> Value {
    json!({
        "repository": UPSTREAM_OWNER_REPO,
        "source_revision": UPSTREAM_REVISION,
        "version": UPSTREAM_VERSION,
        "license": "MIT",
        "lean_toolchain": LEAN_TOOLCHAIN,
        "cargo_version": provider.cargo_version,
        "rustc_version": provider.rustc_version,
        "lean_version": provider.lean_version,
        "lake_version": provider.lake_version,
        "engine_build_command": "cargo build --locked --release --bin open-ontologies",
        "checker_build_command": "cd lean && lake build oo-cert oo-horn",
        "engine_invocation": "open-ontologies --no-connect --data-dir <external-store> batch --bail -",
        "engine_sha256": provider.engine_sha256,
        "oo_cert_sha256": provider.oo_cert_sha256,
        "oo_horn_sha256": provider.oo_horn_sha256,
    })
}

fn artifact_member(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("provider report is missing string field {key:?}"))
}

fn run_verify(options: VerifyOptions) -> Result<(Value, i32), String> {
    if !["rdfs", "owl-rl", "owl-rl-ext"].contains(&options.profile.as_str()) {
        return Err("--profile must be rdfs, owl-rl, or owl-rl-ext".into());
    }
    let runtime_root = ensure_outside_checkout(&options.runtime_root, true)?;
    let out_dir = resolve_new_out_dir(&runtime_root, &options.out_dir)?;
    let provider_path = provider_root(&runtime_root, options.provider_root.as_deref());
    validate_source(&provider_path)?;
    let source = canonical_input(&options.source, "source graph")?;
    let projection = canonical_input(&options.projection, "retrieved projection")?;
    let goals = canonical_input(&options.goals, "claim graph")?;
    let rules = options
        .rules
        .as_deref()
        .map(|path| canonical_input(path, "supplied rule table"))
        .transpose()?;
    let input_hashes = json!({
        "source_graph_sha256": input_digest(&source, "source graph")?,
        "projection_sha256": input_digest(&projection, "retrieved projection")?,
        "claim_graph_sha256": input_digest(&goals, "claim graph")?,
        "supplied_rules_sha256": rules.as_deref().map(|path| input_digest(path, "supplied rule table")).transpose()?,
    });
    let provider = build_provider(&provider_path, &runtime_root)?;
    let preserve_root = out_dir.join("certificates");
    let checker = if rules.is_some() {
        &provider.oo_horn
    } else {
        &provider.oo_cert
    };
    let source_arg = utf8_path(&source, "source graph")?;
    let projection_arg = utf8_path(&projection, "retrieved projection")?;
    let goals_arg = utf8_path(&goals, "claim graph")?;
    let preserve_out_arg = utf8_path(&preserve_root, "certificate output")?;
    let checker_arg = utf8_path(checker, "Lean checker")?;
    let mut preserve_args = vec![
        "--projection".to_owned(),
        projection_arg,
        "--goals".to_owned(),
        goals_arg,
        "--profile".to_owned(),
        options.profile.clone(),
        "--out".to_owned(),
        preserve_out_arg,
        "--checker".to_owned(),
        checker_arg,
        "--require-checker".to_owned(),
    ];
    if let Some(rules_path) = rules.as_deref() {
        preserve_args.push("--rules".into());
        preserve_args.push(utf8_path(rules_path, "supplied rule table")?);
    }
    let commands = [
        create_batch_command("load", &[source_arg]),
        create_batch_command("preserve", &preserve_args),
    ];
    let (process, stdout, _) = run_batch(
        &provider,
        &out_dir.join("store"),
        &commands,
        &out_dir.join("tmp"),
    )?;
    if ![Some(0), Some(1), Some(2)].contains(&process.status.code()) {
        return Err(format!(
            "provider terminated without a meaningful preservation status: {} {}",
            process.status,
            String::from_utf8_lossy(&process.stderr).trim()
        ));
    }
    let provider_report = extract_preservation(&stdout)?;
    let goals_value = provider_report
        .get("per_goal")
        .and_then(Value::as_array)
        .ok_or_else(|| "provider report has no per_goal array".to_owned())?;
    if goals_value.is_empty() {
        return Err("provider returned an empty claim set; refusing a vacuous result".into());
    }
    let preserve_root = preserve_root
        .canonicalize()
        .map_err(|error| format!("provider did not create its certificate directory: {error}"))?;
    let source_root = preserve_root.join("source");
    let projection_root = preserve_root.join("projection");
    let supplied_rules = rules.is_some();
    let source_fixpoint_reached = provider_report
        .get("source_fixpoint_reached")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let projection_fixpoint_reached = provider_report
        .get("projection_fixpoint_reached")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let source_certificate = check_full_certificate(&provider, &source_root, supplied_rules)?;
    let projection_certificate =
        check_full_certificate(&provider, &projection_root, supplied_rules)?;
    let mut claim_reports = Vec::with_capacity(goals_value.len());
    let mut any_finding = false;
    let mut every_claim_checked_or_asserted = true;
    let refused_claims = provider_report
        .get("refused_goals")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !refused_claims.is_empty() {
        any_finding = true;
        every_claim_checked_or_asserted = false;
    }
    for item in goals_value {
        let id = artifact_member(item, "id")?;
        let claim = artifact_member(item, "goal")?;
        let source_membership = artifact_member(item, "source")?;
        let projection_membership = artifact_member(item, "projection")?;
        let verdict = artifact_member(item, "verdict")?;
        let source_has_claim =
            membership_contains(&source_root, supplied_rules, &source_membership, &claim)?;
        let projection_has_claim = membership_contains(
            &projection_root,
            supplied_rules,
            &projection_membership,
            &claim,
        )?;
        if source_has_claim != (source_membership != "not_derivable")
            || projection_has_claim != (projection_membership != "not_derivable")
        {
            return Err(format!(
                "provider membership for claim {claim:?} does not match its certificate artifacts"
            ));
        }
        let bounded_by_iteration_cap = item
            .get("bounded_by_iteration_cap")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let (status, evidence) = match verdict.as_str() {
            "preserved_checked" if !supplied_rules => {
                if projection_membership != "derived" || !source_has_claim {
                    return Err(format!(
                        "provider marked unsupported claim {claim:?} as preserved_checked"
                    ));
                }
                let evidence = check_goal_certificate(
                    &provider,
                    &preserve_root,
                    &projection_root,
                    &id,
                    false,
                )?;
                let goal_derivation = preserve_root
                    .join("goals")
                    .join(&id)
                    .join("derivations.tsv");
                if !derived_contains(&goal_derivation, false, &claim)? {
                    return Err(format!(
                        "checked goal certificate does not conclude claim {claim:?}"
                    ));
                }
                ("preserved_checked", Some(evidence))
            }
            "preserved_under_supplied_rules_checked" if supplied_rules => {
                if projection_membership != "derived" || !source_has_claim {
                    return Err(format!("provider marked unsupported claim {claim:?} as preserved under supplied rules"));
                }
                let evidence =
                    check_goal_certificate(&provider, &preserve_root, &projection_root, &id, true)?;
                let goal_derivation = preserve_root.join("goals").join(&id).join("horn.tsv");
                if !derived_contains(&goal_derivation, true, &claim)? {
                    return Err(format!(
                        "checked supplied-rule certificate does not conclude claim {claim:?}"
                    ));
                }
                ("preserved_under_supplied_rules_checked", Some(evidence))
            }
            "preserved_asserted" => {
                if projection_membership != "asserted" || !projection_has_claim || !source_has_claim
                {
                    return Err(format!(
                        "provider marked non-asserted claim {claim:?} as preserved_asserted"
                    ));
                }
                ("preserved_asserted", None)
            }
            "lost_under_profile_unchecked" => {
                if !source_has_claim || projection_has_claim {
                    return Err(format!(
                        "provider loss verdict does not match claim artifacts for {claim:?}"
                    ));
                }
                any_finding = true;
                every_claim_checked_or_asserted = false;
                (
                    if bounded_by_iteration_cap {
                        "undetermined_at_iteration_cap"
                    } else {
                        "not_derived_from_projection_under_profile"
                    },
                    None,
                )
            }
            "ungrounded_in_source" => {
                if source_has_claim || projection_has_claim {
                    return Err(format!(
                        "provider ungrounded verdict does not match claim artifacts for {claim:?}"
                    ));
                }
                any_finding = true;
                every_claim_checked_or_asserted = false;
                (
                    if bounded_by_iteration_cap {
                        "undetermined_at_iteration_cap"
                    } else {
                        "not_derived_from_source_under_profile"
                    },
                    None,
                )
            }
            "projection_only" => {
                if source_has_claim || !projection_has_claim {
                    return Err(format!("provider projection-only verdict does not match claim artifacts for {claim:?}"));
                }
                any_finding = true;
                every_claim_checked_or_asserted = false;
                (
                    if bounded_by_iteration_cap {
                        "undetermined_at_iteration_cap"
                    } else {
                        "projection_only_engine_disagreement"
                    },
                    None,
                )
            }
            "refused" => {
                any_finding = true;
                every_claim_checked_or_asserted = false;
                ("refused_unformalized_claim", None)
            }
            "preserved_unchecked" | "certificate_rejected" => {
                return Err(format!(
                    "provider returned {verdict} despite the required pinned checker for claim {claim}"
                ));
            }
            other => return Err(format!("unsupported provider verdict {other:?}")),
        };
        if source_membership == "derived" && source_certificate.theorem.is_empty() {
            return Err("source derivation was not checked".into());
        }
        if projection_membership == "derived" && projection_certificate.theorem.is_empty() {
            return Err("projection derivation was not checked".into());
        }
        let evidence_json = evidence.map(|evidence| {
            json!({
                "theorem": evidence.theorem,
                "checker_command": evidence.command,
                "certificate_subject_sha256": evidence.subject_sha256,
                "checker_result": evidence.stdout,
            })
        });
        claim_reports.push(json!({
            "id": id,
            "claim": claim,
            "source_membership": source_membership,
            "projection_membership": projection_membership,
            "status": status,
            "bounded_by_iteration_cap": bounded_by_iteration_cap,
            "evidence": evidence_json,
            "limits": "A missing derivation means only not derived under this profile and rule table; it is not proof of falsity or general non-entailment.",
        }));
    }
    if input_hashes["source_graph_sha256"] != json!(input_digest(&source, "source graph")?)
        || input_hashes["projection_sha256"]
            != json!(input_digest(&projection, "retrieved projection")?)
        || input_hashes["claim_graph_sha256"] != json!(input_digest(&goals, "claim graph")?)
    {
        return Err("an input graph changed while verification was running".into());
    }
    if let Some(rules_path) = rules.as_deref() {
        if input_hashes["supplied_rules_sha256"]
            != json!(input_digest(rules_path, "supplied rule table")?)
        {
            return Err("the supplied rule table changed while verification was running".into());
        }
    }
    let provider_exit = provider_report
        .get("exit_code")
        .and_then(Value::as_i64)
        .unwrap_or(2) as i32;
    let result_exit = if provider_exit == 2 {
        2
    } else if any_finding || provider_exit == 1 {
        1
    } else {
        0
    };
    let has_disagreement = provider_report
        .get("disagreement")
        .is_some_and(|value| !value.is_null());
    let status = if result_exit == 2 {
        if has_disagreement {
            "engine_disagreement"
        } else {
            "incomplete"
        }
    } else if result_exit == 1 {
        "finding"
    } else {
        "complete"
    };
    let report = json!({
        "format": "agent-canon-ontology-preservation/1",
        "status": status,
        "provider": provider_provenance(&provider),
        "inputs": input_hashes,
        "profile": provider_report.get("profile").cloned().unwrap_or(json!(options.profile)),
        "rule_source": if supplied_rules { "supplied_horn_table" } else { "built_in_profile" },
        "rule_table_sha256": provider_report.get("rules_sha256").cloned().unwrap_or(Value::Null),
        "source_fixpoint_reached": source_fixpoint_reached,
        "projection_fixpoint_reached": projection_fixpoint_reached,
        "source_iterations": provider_report.get("source_iterations").cloned().unwrap_or(Value::Null),
        "projection_iterations": provider_report.get("projection_iterations").cloned().unwrap_or(Value::Null),
        "iteration_cap": provider_report.get("iteration_cap").cloned().unwrap_or(Value::Null),
        "subset": provider_report.get("subset").cloned().unwrap_or(Value::Null),
        "monotonicity": provider_report.get("monotonicity").cloned().unwrap_or(Value::Null),
        "disagreement": provider_report.get("disagreement").cloned().unwrap_or(Value::Null),
        "source_hygiene": provider_report.get("source_hygiene").cloned().unwrap_or(Value::Null),
        "source_certificate": {
            "theorem": source_certificate.theorem,
            "subject_sha256": source_certificate.subject_sha256,
        },
        "projection_certificate": {
            "theorem": projection_certificate.theorem,
            "subject_sha256": projection_certificate.subject_sha256,
        },
        "claims": claim_reports,
        "refused_claims": refused_claims,
        "all_claims_checked_or_asserted": every_claim_checked_or_asserted,
        "artifacts": { "directory": preserve_root },
        "limits": [
            "Certificate soundness applies to the supplied asserted graph and the pinned rule profile; source-document truth and natural-language-to-RDF fidelity are outside the checker.",
            "A negative result is bounded by the selected rule table and does not establish that the claim is false or generally not entailed.",
            "The built-in OWL rule profile is an engine-defined fragment, not OWL completeness. Supplied-rule results are conditional on the supplied rules.",
        ],
    });
    write_report(&out_dir, &report)?;
    Ok((report, result_exit))
}

fn run_preview(options: PreviewOptions) -> Result<(Value, i32), String> {
    if !["delta", "replacement"].contains(&options.mode.as_str()) {
        return Err("--mode must be delta or replacement".into());
    }
    let runtime_root = ensure_outside_checkout(&options.runtime_root, true)?;
    let out_dir = resolve_new_out_dir(&runtime_root, &options.out_dir)?;
    let provider_path = provider_root(&runtime_root, options.provider_root.as_deref());
    validate_source(&provider_path)?;
    let base = canonical_input(&options.base, "base ontology")?;
    let proposed = canonical_input(&options.proposed, "proposed ontology")?;
    let input_hashes = json!({
        "base_sha256": input_digest(&base, "base ontology")?,
        "proposed_sha256": input_digest(&proposed, "proposed ontology")?,
    });
    let provider = build_provider(&provider_path, &runtime_root)?;
    let base_arg = utf8_path(&base, "base ontology")?;
    let proposed_arg = utf8_path(&proposed, "proposed ontology")?;
    let full_proposal = if options.mode == "delta" {
        let merged = out_dir.join("proposed-union.nt");
        let merged_arg = utf8_path(&merged, "combined proposal")?;
        let materialize = [
            create_batch_command("load", std::slice::from_ref(&base_arg)),
            create_batch_command("load", &[proposed_arg]),
            create_batch_command("save", &[merged_arg, "--format".into(), "ntriples".into()]),
        ];
        let (materialized, _, _) = run_batch(
            &provider,
            &out_dir.join("materialize-store"),
            &materialize,
            &out_dir.join("tmp/materialize"),
        )?;
        if !materialized.status.success() || !merged.is_file() {
            return Err(format!(
                "could not materialize the delta with the base (no ontology change was applied): {} {}",
                materialized.status,
                String::from_utf8_lossy(&materialized.stderr).trim()
            ));
        }
        Some(merged)
    } else {
        None
    };
    let evaluated_graph = full_proposal.as_deref().unwrap_or(&proposed);
    let evaluated_graph_arg = utf8_path(evaluated_graph, "evaluated proposal")?;
    let evaluated_graph_sha256 = input_digest(evaluated_graph, "evaluated proposal")?;
    let commands = [
        create_batch_command("load", &[base_arg]),
        create_batch_command("plan", &[evaluated_graph_arg, "--no-logic-check".into()]),
    ];
    let (process, stdout, provider_pid) = run_batch(
        &provider,
        &out_dir.join("plan-store"),
        &commands,
        &out_dir.join("tmp/plan"),
    )?;
    if !process.status.success() {
        return Err(format!(
            "read-only ontology preview could not complete (no change was applied): {} {}",
            process.status,
            String::from_utf8_lossy(&process.stderr).trim()
        ));
    }
    let provider_report = extract_plan(&stdout)?;
    let conservativity = provider_report
        .get("conservativity")
        .cloned()
        .unwrap_or(Value::Null);
    if conservativity.get("ran") != Some(&Value::Bool(true)) {
        return Err(format!(
            "semantic preview did not run: {}",
            conservativity
                .get("skipped")
                .and_then(Value::as_str)
                .unwrap_or("provider omitted the conservativity result")
        ));
    }
    let certificate_root = out_dir
        .join("tmp/plan")
        .join(format!("oo-plan-conservativity-{provider_pid}"));
    let extended_certificate =
        check_full_certificate(&provider, &certificate_root.join("source"), false)?;
    let base_certificate =
        check_full_certificate(&provider, &certificate_root.join("projection"), false)?;
    for (side, artifact) in [
        ("extended", conservativity.get("extended_certificate")),
        ("base", conservativity.get("base_certificate")),
    ] {
        if artifact
            .and_then(|value| value.get("verdict"))
            .and_then(Value::as_str)
            != Some("checked")
        {
            return Err(format!(
                "provider did not report a checker-accepted {side} certificate"
            ));
        }
    }
    if input_hashes["base_sha256"] != json!(input_digest(&base, "base ontology")?)
        || input_hashes["proposed_sha256"] != json!(input_digest(&proposed, "proposed ontology")?)
        || evaluated_graph_sha256 != input_digest(evaluated_graph, "evaluated proposal")?
    {
        return Err("an ontology input changed while preview was running".into());
    }
    let verdict = conservativity
        .get("conservativity_verdict")
        .and_then(Value::as_str)
        .unwrap_or("undetermined");
    let status = match verdict {
        "not_conservative_under_rule_table" => "new_consequences_found",
        "conservative_under_rule_table" => "no_new_consequences_found_under_rule_table",
        "undecided_engine_soundness_violation" => "engine_disagreement",
        "undecided_scan_truncated" => "undetermined_scan_truncated",
        "undecided_not_an_extension" => "undetermined_not_an_extension",
        _ => "undetermined_under_rule_table",
    };
    let report = json!({
        "format": "agent-canon-ontology-preview/1",
        "status": status,
        "requested_mode": options.mode,
        "evaluated_graph_mode": if full_proposal.is_some() { "replacement_materialized_from_delta" } else { "replacement" },
        "provider": provider_provenance(&provider),
        "inputs": input_hashes,
        "evaluated_graph_sha256": evaluated_graph_sha256,
        "conservativity": conservativity,
        "base_certificate": {
            "theorem": base_certificate.theorem,
            "subject_sha256": base_certificate.subject_sha256,
        },
        "extended_certificate": {
            "theorem": extended_certificate.theorem,
            "subject_sha256": extended_certificate.subject_sha256,
        },
        "risk_score": provider_report.get("risk_score").cloned().unwrap_or(Value::Null),
        "new_consequences_over_old_signature": conservativity.get("new_consequences_over_old_signature_total").cloned().unwrap_or(Value::Null),
        "new_consequences_total": conservativity.get("new_consequences_total").cloned().unwrap_or(Value::Null),
        "not_examined": conservativity.get("not_examined").cloned().unwrap_or(Value::Null),
        "artifacts": {
            "directory": out_dir,
            "combined_proposal": full_proposal,
        },
        "applied": false,
        "limits": [
            "The result describes new consequences under the pinned engine's Horn rule table and old signature; it is not a general OWL conservativity proof.",
            "No apply, rollback, monitor, or live ontology command is run.",
            "A missing or truncated scan is undetermined, not a clean preview.",
        ],
    });
    write_report(&out_dir, &report)?;
    Ok((report, 0))
}

fn write_report(out_dir: &Path, report: &Value) -> Result<(), String> {
    let path = out_dir.join("agent-canon-ontology-report.json");
    let serialized = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("cannot serialize ontology report: {error}"))?;
    use std::io::Write;
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
    file.write_all(&serialized)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn parse_args(args: &[String]) -> Result<Action, String> {
    if args.is_empty() || (args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h" | "help"))
    {
        return Ok(Action::Help);
    }
    let command = args[0].as_str();
    if args
        .get(1)
        .is_some_and(|arg| arg == "--help" || arg == "-h")
    {
        return Ok(Action::Help);
    }
    let mut values = BTreeMap::new();
    let mut index = 1;
    while index < args.len() {
        let key = args[index].as_str();
        if !key.starts_with("--") {
            return Err(format!("unexpected argument {key:?}"));
        }
        if index + 1 >= args.len() || args[index + 1].starts_with("--") {
            return Err(format!("option {key} requires a value"));
        }
        if values
            .insert(key.to_owned(), args[index + 1].clone())
            .is_some()
        {
            return Err(format!("option {key} was specified more than once"));
        }
        index += 2;
    }
    let take = |values: &mut BTreeMap<String, String>, name: &str| -> Result<PathBuf, String> {
        values
            .remove(name)
            .map(PathBuf::from)
            .ok_or_else(|| format!("missing required option {name}"))
    };
    let optional =
        |values: &mut BTreeMap<String, String>, name: &str| values.remove(name).map(PathBuf::from);
    let ensure_empty = |values: &BTreeMap<String, String>| -> Result<(), String> {
        if values.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "unrecognized options: {}",
                values.keys().cloned().collect::<Vec<_>>().join(", ")
            ))
        }
    };
    match command {
        "prepare" => {
            let runtime_root = take(&mut values, "--runtime-root")?;
            ensure_empty(&values)?;
            Ok(Action::Prepare { runtime_root })
        }
        "verify" => {
            let runtime_root = take(&mut values, "--runtime-root")?;
            let provider_root = optional(&mut values, "--provider-root");
            let out_dir = take(&mut values, "--out-dir")?;
            let source = take(&mut values, "--source")?;
            let projection = take(&mut values, "--projection")?;
            let goals = take(&mut values, "--goals")?;
            let profile = values
                .remove("--profile")
                .unwrap_or_else(|| "owl-rl".into());
            let rules = optional(&mut values, "--rules");
            ensure_empty(&values)?;
            Ok(Action::Verify(VerifyOptions {
                runtime_root,
                provider_root,
                out_dir,
                source,
                projection,
                goals,
                profile,
                rules,
            }))
        }
        "preview" => {
            let runtime_root = take(&mut values, "--runtime-root")?;
            let provider_root = optional(&mut values, "--provider-root");
            let out_dir = take(&mut values, "--out-dir")?;
            let base = take(&mut values, "--base")?;
            let proposed = take(&mut values, "--proposed")?;
            let mode = values
                .remove("--mode")
                .ok_or_else(|| "missing required option --mode".to_owned())?;
            ensure_empty(&values)?;
            Ok(Action::Preview(PreviewOptions {
                runtime_root,
                provider_root,
                out_dir,
                base,
                proposed,
                mode,
            }))
        }
        other => Err(format!("unknown ontology command {other:?}")),
    }
}

pub fn run(args: &[String]) -> i32 {
    let action = match parse_args(args) {
        Ok(action) => action,
        Err(error) => {
            eprintln!("agent-canon formal-proof ontology: {error}\n{HELP}");
            return 2;
        }
    };
    let result = match action {
        Action::Help => {
            print!("{HELP}");
            return 0;
        }
        Action::Prepare { runtime_root } => {
            prepare_provider(&runtime_root).map(|report| (report, 0))
        }
        Action::Verify(options) => run_verify(options),
        Action::Preview(options) => run_preview(options),
    };
    match result {
        Ok((report, exit_code)) => match serde_json::to_string_pretty(&report) {
            Ok(rendered) => {
                println!("{rendered}");
                exit_code
            }
            Err(error) => {
                eprintln!(
                    "agent-canon formal-proof ontology: report serialization failed: {error}"
                );
                2
            }
        },
        Err(error) => {
            eprintln!("agent-canon formal-proof ontology: incomplete: {error}");
            2
        }
    }
}
