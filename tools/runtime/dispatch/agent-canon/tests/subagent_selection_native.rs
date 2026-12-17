// @dependency-start
// contract test
// responsibility Calls the native subagent-selection and receipt APIs from frozen Python inputs and compares old outputs.
// upstream implementation ../src/subagent_selection.rs owns the pure native APIs.
// upstream reference ../../../../../tests/fixtures/subagent_selection/python_golden.json freezes CPython 3.12.3 outputs.
// @dependency-end

use agent_canon::python_json::{
    canonical_json_ascii_bytes, parse_json, JsonArray, JsonObject, JsonString, JsonValue,
};
use agent_canon::subagent_selection::{
    build_coordination_receipt, select_subagents, SubagentSelection,
};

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

fn object(fields: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(JsonObject(
        fields
            .into_iter()
            .map(|(key, value)| (JsonString::from_text(key), value))
            .collect(),
    ))
}

fn native_output(selection: &SubagentSelection) -> JsonValue {
    object(vec![
        ("ok", JsonValue::Bool(true)),
        ("result", selection.to_json_value()),
    ])
}

fn assert_selection_output(actual: &JsonValue, expected: &JsonValue) {
    assert_eq!(
        canonical_json_ascii_bytes(field(actual, "ok")).unwrap(),
        canonical_json_ascii_bytes(field(expected, "ok")).unwrap()
    );
    let actual_result = field(actual, "result");
    let expected_result = field(expected, "result");
    let (JsonValue::Object(actual_fields), JsonValue::Object(expected_fields)) =
        (actual_result, expected_result)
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
    let golden = parse_json(GOLDEN).expect("frozen CPython subagent corpus parses");
    let source_hash = text(field(&golden, "source_hash"))
        .to_text()
        .expect("frozen source hash is valid Unicode");
    assert_eq!(
        source_hash,
        "d150068d613d119d7dc305cdf0329c6367b6d13d604d16e7425c49dec0136bd9"
    );
    let cases = field(&golden, "cases");
    let JsonValue::Array(JsonArray(cases)) = cases else {
        panic!("frozen subagent cases are an array");
    };
    assert_eq!(cases.len(), 58);

    for case in cases {
        let case_name = text(field(case, "name"))
            .to_text()
            .expect("frozen case name is valid Unicode");
        let expected = field(case, "output");
        let expected_success = matches!(field(expected, "ok"), JsonValue::Bool(true));
        match select_subagents(field(case, "payload"), None) {
            Ok(selection) => {
                assert!(
                    expected_success,
                    "native selection unexpectedly accepted {case_name}"
                );
                let actual = native_output(&selection);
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
