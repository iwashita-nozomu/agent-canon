// @dependency-start
// contract test
// responsibility Verifies that the default native binary keeps metadata and wiki operations without the optional content provider.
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

fn invoke(runtime: &Path, log: &Path, argv: &[&str], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args(argv)
        .arg("--runtime-root")
        .arg(runtime)
        .arg("--log-root")
        .arg(log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn native AgentCanon CLI");
    if let Some(input) = input {
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(input)
            .expect("write command input");
    }
    child.wait_with_output().expect("wait for native CLI")
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn default_binary_keeps_wiki_and_metadata_search_without_memvid() {
    let temp = tempfile::tempdir().expect("temporary roots");
    let runtime = temp.path().join("runtime");
    let log = temp.path().join("private-log");
    let source_body = "The source-only phrase is lighthouse.\n";
    let added = invoke(
        &runtime,
        &log,
        &["k", "add", "source", "--stdin"],
        Some(source_body.as_bytes()),
    );
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let source: Value = serde_json::from_slice(&added.stdout).expect("source receipt JSON");
    let locator = source["locator"].as_str().expect("source locator");
    let source_record = runtime.join("spool/private-feedback").join(locator);
    let content_digest = format!("sha256:{}", sha256(&std::fs::read(source_record).unwrap()));
    let source_allowlist = format!("{locator}={content_digest}");
    let draft = json!({
        "schema": "agent-canon.private-wiki-page.v1",
        "title": "Source-backed concept",
        "scope": "the fixture task",
        "claims": [{
            "id": "claim-1",
            "text": "The source-backed concept includes a lighthouse.",
            "sources": [{
                "locator": locator,
                "content_digest": content_digest,
                "span": "source-only phrase is lighthouse"
            }]
        }],
        "related_pages": [],
        "open_questions": []
    });
    let revised = invoke(
        &runtime,
        &log,
        &[
            "k",
            "wiki",
            "revise",
            "source-backed",
            "--allow-source",
            &source_allowlist,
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
    let page: Value = serde_json::from_slice(&read.stdout).expect("wiki read JSON");
    assert_eq!(page["status"], "current");
    assert_eq!(page["content"]["claims"][0]["id"], "claim-1");

    let metadata_search = invoke(&runtime, &log, &["k", "search", "--query", "source"], None);
    assert!(metadata_search.status.success());
    let metadata_payload: Value =
        serde_json::from_slice(&metadata_search.stdout).expect("metadata search JSON");
    let fields = metadata_payload
        .as_object()
        .expect("metadata search object");
    assert_eq!(fields.len(), 3);
    assert!(fields.contains_key("schema"));
    assert!(fields.contains_key("status"));
    assert!(fields.contains_key("results"));
    assert!(metadata_payload["results"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));

    let body_search = invoke(
        &runtime,
        &log,
        &["k", "search", "--content", "--query", "lighthouse"],
        None,
    );
    assert_eq!(body_search.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&body_search.stderr).expect("error JSON");
    assert_eq!(error["code"], "content_search_unavailable");
    let comparison = invoke(
        &runtime,
        &log,
        &["k", "search", "--compare", "--query", "lighthouse"],
        None,
    );
    assert_eq!(comparison.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&comparison.stderr).expect("comparison error JSON");
    assert_eq!(error["code"], "content_search_unavailable");
    assert!(!runtime.join("private-feedback-search").exists());
}
