//! End-to-end acceptance for the optional pinned Open Ontologies provider.
//!
//! Run explicitly after preparing the pinned source and its Rust/Lean tools:
//! `AGENT_CANON_OPEN_ONTOLOGIES_ROOT=/path/to/open-ontologies cargo test
//! --manifest-path tools/runtime/dispatch/agent-canon/Cargo.toml
//! --test open_ontology_acceptance -- --ignored --nocapture`.

use serde_json::Value;
use sha2::Digest;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/open_ontology")
        .join(name)
}

fn run_provider(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["formal-proof", "ontology"])
        .args(args)
        .env("OO_CERT", "/bin/true")
        .env("OO_HORN", "/bin/true")
        .output()
        .expect("start AgentCanon native CLI")
}

fn report(output: &std::process::Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "expected JSON report, got stdout={:?}, stderr={:?}: {error}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[test]
fn optional_provider_pin_is_registered_outside_the_shared_image() {
    let manifest_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../agent-canon-environment.toml");
    let manifest = fs::read_to_string(manifest_path).expect("read environment manifest");
    let manifest = manifest
        .parse::<toml_edit::DocumentMut>()
        .expect("parse environment manifest");
    let provider = &manifest["external_provider"]["open_ontologies"];
    assert_eq!(
        provider["source_revision"].as_str(),
        Some("2ecb50c2ca7e99778d767251ec8ca64146c1669f")
    );
    assert_eq!(provider["version"].as_str(), Some("2.1.0"));
    assert_eq!(provider["license"].as_str(), Some("MIT"));
    assert_eq!(
        provider["lean_toolchain"].as_str(),
        Some("leanprover/lean4:v4.33.1")
    );
    assert_eq!(
        provider["agent_canon_image_install_policy"].as_str(),
        Some("not installed in the shared image; the provider is fetched and built only when explicitly selected")
    );
}

#[test]
fn ontology_help_and_checkout_boundary_stay_on_the_provider_route() {
    let help = run_provider(&["--help"]);
    assert!(help.status.success());
    let stdout = String::from_utf8(help.stdout).expect("UTF-8 help");
    assert!(stdout.contains("formal-proof ontology prepare"));
    assert!(stdout.contains("formal-proof ontology verify"));
    assert!(stdout.contains("formal-proof ontology preview"));

    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .expect("locate source checkout")
        .canonicalize()
        .expect("resolve source checkout");
    let forbidden = checkout.join(format!(".ontology-boundary-probe-{}", std::process::id()));
    assert!(!forbidden.exists());
    let refusal = run_provider(&["prepare", "--runtime-root", forbidden.to_str().unwrap()]);
    assert_eq!(refusal.status.code(), Some(2));
    let stderr = String::from_utf8(refusal.stderr).expect("UTF-8 diagnostic");
    assert!(stderr.contains("inside the AgentCanon checkout"), "{stderr}");
    assert!(!forbidden.exists());
}

#[test]
fn retired_scaffold_flags_do_not_enter_the_ontology_route() {
    let result = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(["formal-proof", "--claim", "a value equals itself"])
        .output()
        .expect("start AgentCanon native CLI");
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostic");
    assert!(stderr.contains("formal-proof ontology"), "{stderr}");
}

#[test]
#[ignore = "requires the pinned Open Ontologies source and its Cargo/Lean toolchains"]
fn pinned_provider_checks_claims_and_previews_delta_without_applying_it() {
    let source_root = std::env::var_os("AGENT_CANON_OPEN_ONTOLOGIES_ROOT")
        .map(PathBuf::from)
        .expect("set AGENT_CANON_OPEN_ONTOLOGIES_ROOT to the pinned upstream source checkout");
    let runtime = tempfile::tempdir().expect("create external task runtime");
    let runtime_path = runtime.path();

    let preserved = run_provider(&[
        "verify",
        "--runtime-root",
        runtime_path.to_str().unwrap(),
        "--provider-root",
        source_root.to_str().unwrap(),
        "--out-dir",
        "preserved",
        "--source",
        fixture("source.ttl").to_str().unwrap(),
        "--projection",
        fixture("projection-preserved.ttl").to_str().unwrap(),
        "--goals",
        fixture("goals.ttl").to_str().unwrap(),
        "--profile",
        "owl-rl-ext",
    ]);
    assert_eq!(preserved.status.code(), Some(0));
    let preserved = report(&preserved);
    assert_eq!(preserved["status"], "complete");
    let claims = preserved["claims"].as_array().expect("claim results");
    assert_eq!(claims.len(), 3);
    assert!(claims
        .iter()
        .any(|claim| claim["status"] == "preserved_asserted"));
    let checked = claims
        .iter()
        .find(|claim| claim["status"] == "preserved_checked")
        .expect("derived claim has a checker result");
    assert_eq!(checked["evidence"]["theorem"], "OOCert.certificate_sound");
    let checker_path = source_root.join("lean/.lake/build/bin/oo-cert");
    let checker_bytes = fs::read(&checker_path).expect("read pinned checker binary");
    let checker_digest = format!("{:x}", sha2::Sha256::digest(checker_bytes));
    assert_eq!(preserved["provider"]["oo_cert_sha256"], checker_digest);

    let supplied_rules = run_provider(&[
        "verify",
        "--runtime-root",
        runtime_path.to_str().unwrap(),
        "--provider-root",
        source_root.to_str().unwrap(),
        "--out-dir",
        "supplied-rules",
        "--source",
        fixture("suppliers.ttl").to_str().unwrap(),
        "--projection",
        fixture("suppliers.ttl").to_str().unwrap(),
        "--goals",
        fixture("suppliers-goals.ttl").to_str().unwrap(),
        "--profile",
        "owl-rl",
        "--rules",
        fixture("supplied-rules.tsv").to_str().unwrap(),
    ]);
    assert_eq!(supplied_rules.status.code(), Some(0));
    let supplied_rules = report(&supplied_rules);
    assert_eq!(supplied_rules["rule_source"], "supplied_horn_table");
    assert_eq!(
        supplied_rules["claims"][0]["status"],
        "preserved_under_supplied_rules_checked"
    );
    assert_eq!(
        supplied_rules["claims"][0]["evidence"]["theorem"],
        "OOCert.horn_certificate_sound"
    );

    let lost = run_provider(&[
        "verify",
        "--runtime-root",
        runtime_path.to_str().unwrap(),
        "--provider-root",
        source_root.to_str().unwrap(),
        "--out-dir",
        "lost",
        "--source",
        fixture("source.ttl").to_str().unwrap(),
        "--projection",
        fixture("projection-lost.ttl").to_str().unwrap(),
        "--goals",
        fixture("goals.ttl").to_str().unwrap(),
        "--profile",
        "owl-rl-ext",
    ]);
    assert_eq!(lost.status.code(), Some(1));
    let lost = report(&lost);
    assert_eq!(lost["status"], "finding");
    assert!(lost["claims"]
        .as_array()
        .unwrap()
        .iter()
        .any(|claim| { claim["status"] == "not_derived_from_projection_under_profile" }));

    let preview = run_provider(&[
        "preview",
        "--runtime-root",
        runtime_path.to_str().unwrap(),
        "--provider-root",
        source_root.to_str().unwrap(),
        "--out-dir",
        "preview",
        "--base",
        fixture("base.ttl").to_str().unwrap(),
        "--proposed",
        fixture("domain-delta.ttl").to_str().unwrap(),
        "--mode",
        "delta",
    ]);
    assert_eq!(preview.status.code(), Some(0));
    let preview = report(&preview);
    assert_eq!(preview["status"], "new_consequences_found");
    assert_eq!(preview["requested_mode"], "delta");
    assert_eq!(preview["applied"], false);
    assert_eq!(
        preview["conservativity"]["conservativity_verdict"],
        "not_conservative_under_rule_table"
    );
    assert!(
        preview["conservativity"]["new_consequences_over_old_signature_total"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
}
