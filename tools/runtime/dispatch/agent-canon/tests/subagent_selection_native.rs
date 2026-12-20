// @dependency-start
// contract test
// responsibility Keeps external coordination results distinct from untrusted payload fields.
// upstream implementation ../src/subagent_selection.rs owns the pure native APIs.
// @dependency-end

use agent_canon::python_json::{parse_json, JsonString, JsonValue};
use agent_canon::subagent_selection::{build_coordination_receipt, select_subagents};

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    let JsonValue::Object(object) = value else {
        panic!("subagent-selection value is an object");
    };
    object
        .0
        .iter()
        .rev()
        .find(|(candidate, _)| candidate.equals_text(key))
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("subagent-selection field is present: {key}"))
}

fn text(value: &JsonValue) -> &JsonString {
    let JsonValue::String(value) = value else {
        panic!("subagent-selection value is a string");
    };
    value
}

#[test]
fn coordination_receipt_does_not_infer_success_from_textual_tool_response() {
    let payload = parse_json(
        r#"{"hook_event_name":"PostToolUse","session_id":"session","tool_name":"send_message","tool_input":{},"tool_response":"sent"}"#,
    )
    .expect("official PostToolUse input parses");
    let selection = select_subagents(&payload, None).expect("collaboration selection parses");
    let event = JsonValue::String(JsonString::from_text("PostToolUse"));
    let receipt = build_coordination_receipt(&payload, Some(&selection), &event)
        .expect("collaboration receipt is produced");
    assert_eq!(
        text(field(&receipt, "status")).to_text().as_deref(),
        Some("unverified")
    );

    let malformed = parse_json(
        r#"{"hook_event_name":"PostToolUse","tool_name":"send_message","tool_input":{},"tool_response":{"exit_code":0}}"#,
    )
    .expect("malformed result fixture parses");
    let malformed_receipt = build_coordination_receipt(&malformed, Some(&selection), &event)
        .expect("malformed collaboration receipt is produced");
    assert_eq!(
        text(field(&malformed_receipt, "status"))
            .to_text()
            .as_deref(),
        Some("invalid_tool_result")
    );
}

#[test]
fn selection_ignores_untrusted_coordination_capability_fields() {
    let payload = parse_json(
        r#"{
            "tool_name":"send_message",
            "coordination_capability_status":"available",
            "coordination_effective_operations":["send_message"],
            "coordination_evidence_ref":"reports/runtime/capability.json",
            "coordination_mode":"direct_peer"
        }"#,
    )
    .expect("selection input parses");
    let selected = select_subagents(&payload, None).expect("selection succeeds");
    assert_eq!(selected.action.to_text().as_deref(), Some("send_message"));
}
