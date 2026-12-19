// @dependency-start
// contract test
// responsibility Calls the native subagent-selection and receipt APIs from frozen Python inputs and compares old outputs.
// upstream implementation ../src/subagent_selection.rs owns the pure native APIs.
// upstream reference ../../../../../tests/fixtures/subagent_selection/python_golden.json freezes CPython 3.12.3 outputs.
// upstream implementation support/fixture.rs expands shared fields.
// @dependency-end

#[path = "support/fixture.rs"]
mod fixture;

use agent_canon::python_json::{canonical_json_ascii_bytes, parse_json, JsonString, JsonValue};
use agent_canon::subagent_selection::{build_coordination_receipt, select_subagents};

const GOLDEN: &str =
    include_str!("../../../../../tests/fixtures/subagent_selection/python_golden.json");

fn field<'a>(value: &'a JsonValue, key: &str) -> &'a JsonValue {
    let JsonValue::Object(object) = value else {
        panic!("frozen subagent-selection value is an object");
    };
    object
        .0
        .iter()
        .rev()
        .find(|(candidate, _)| candidate.equals_text(key))
        .map(|(_, value)| value)
        .unwrap_or_else(|| panic!("frozen subagent-selection field is present: {key}"))
}

fn text(value: &JsonValue) -> &JsonString {
    let JsonValue::String(value) = value else {
        panic!("frozen subagent-selection value is a string");
    };
    value
}

fn assert_selection_output(actual: &JsonValue, expected: &JsonValue) {
    let (JsonValue::Object(actual_fields), JsonValue::Object(expected_fields)) = (actual, expected)
    else {
        panic!("selection results are objects");
    };
    for (key, actual_value) in &actual_fields.0 {
        let expected_value = expected_fields
            .0
            .iter()
            .find_map(|(candidate, value)| (candidate == key).then_some(value))
            .unwrap_or_else(|| panic!("frozen selection field is present: {key:?}"));
        assert_eq!(
            canonical_json_ascii_bytes(actual_value).unwrap(),
            canonical_json_ascii_bytes(expected_value).unwrap()
        );
    }
    assert_eq!(
        actual_fields.0.len(),
        expected_fields
            .0
            .iter()
            .filter(|(key, _)| !key.equals_text("coordination_receipt"))
            .count(),
        "only the retired receipt projection is excluded from the frozen selection result"
    );
}

#[test]
fn subagent_selection_and_receipt_match_all_frozen_cpython_cases() {
    let cases = fixture::cases(GOLDEN);
    assert_eq!(cases.len(), 58);

    for case in &cases {
        let case_name = text(field(case, "name"))
            .to_text()
            .expect("frozen case name is valid Unicode");
        let expected = field(case, "output");
        let expected_success = !matches!(expected, JsonValue::Null);
        match select_subagents(field(case, "payload"), None) {
            Ok(selection) => {
                assert!(
                    expected_success,
                    "native selection unexpectedly accepted {case_name}"
                );
                let actual = selection.to_json_value();
                assert_selection_output(&actual, expected);
            }
            Err(_) => assert!(
                !expected_success,
                "native selection unexpectedly rejected {case_name}"
            ),
        }
    }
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
