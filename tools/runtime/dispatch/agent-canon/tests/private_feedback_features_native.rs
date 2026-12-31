// @dependency-start
// contract test
// responsibility Verifies metadata, source-linked wiki, and unavailable content search in the default binary.
// upstream implementation ../src/private_feedback.rs owns the default private knowledge route.
// upstream implementation ../src/private_feedback/wiki.rs owns provider-neutral wiki operations.
// downstream design ../../../../../documents/runtime/private-feedback-knowledge.md defines the public command boundary.
// @dependency-end

#![cfg(not(feature = "private-content-search"))]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn invoke(runtime: &Path, log: &Path, args: &[&str], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(args)
        .arg("--runtime-root")
        .arg(runtime)
        .arg("--log-root")
        .arg(log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn native CLI");
    if let Some(input) = input {
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(input)
            .unwrap();
    }
    child.wait_with_output().expect("wait for native CLI")
}

fn sha256(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

#[test]
fn default_binary_keeps_private_wiki_and_metadata_without_content_index() {
    let temp = tempfile::tempdir().unwrap();
    let runtime = temp.path().join("runtime");
    let log = temp.path().join("private-log");
    let body = b"source-only lighthouse phrase\n";
    let added = invoke(
        &runtime,
        &log,
        &["k", "add", "source", "--stdin"],
        Some(body),
    );
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    assert!(!String::from_utf8_lossy(&added.stdout).contains("lighthouse"));
    let source: Value = serde_json::from_slice(&added.stdout).unwrap();
    let locator = source["locator"].as_str().unwrap();
    let record = runtime.join("spool/private-feedback").join(locator);
    let digest = sha256(&std::fs::read(record).unwrap());
    let draft = json!({
        "schema":"agent-canon.private-wiki-page.v1",
        "title":"Source-backed concept",
        "scope":"synthetic fixture",
        "claims":[{"id":"claim-1","text":"The source says lighthouse.","sources":[{
            "locator":locator,"content_digest":digest,"span":"lighthouse phrase"
        }]}],
        "related_pages":[],"open_questions":[]
    });
    let allow = format!("{locator}={digest}");
    let revised = invoke(
        &runtime,
        &log,
        &[
            "k",
            "wiki",
            "revise",
            "source-backed",
            "--allow-source",
            &allow,
            "--stdin",
        ],
        Some(serde_json::to_vec(&draft).unwrap().as_slice()),
    );
    assert!(
        revised.status.success(),
        "{}",
        String::from_utf8_lossy(&revised.stderr)
    );
    let read = invoke(
        &runtime,
        &log,
        &["k", "wiki", "read", "source-backed", "--show"],
        None,
    );
    assert!(
        read.status.success(),
        "{}",
        String::from_utf8_lossy(&read.stderr)
    );
    let page: Value = serde_json::from_slice(&read.stdout).unwrap();
    assert_eq!(page["content"]["claims"][0]["id"], "claim-1");

    let metadata = invoke(&runtime, &log, &["k", "search", "--query", "source"], None);
    assert!(metadata.status.success());
    assert!(!String::from_utf8_lossy(&metadata.stdout).contains("lighthouse phrase"));
    let unavailable = invoke(
        &runtime,
        &log,
        &["k", "search", "--content", "--query", "lighthouse"],
        None,
    );
    assert_eq!(unavailable.status.code(), Some(2));
    assert!(!runtime.join("private-feedback-search").exists());
}
