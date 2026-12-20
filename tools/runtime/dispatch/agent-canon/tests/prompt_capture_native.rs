// @dependency-start
// contract test
// responsibility Checks secret redaction across Unicode boundaries.
// upstream implementation ../src/prompt_capture.rs owns default redaction and prompt capture.
// upstream reference ../../../../../tests/fixtures/prompt_capture/python_golden.json freezes old API inputs and results.
// @dependency-end

use agent_canon::prompt_capture::redact_sensitive_text;
use agent_canon::python_json::{canonical_json_ascii_bytes, parse_json, JsonString, JsonValue};

const GOLDEN: &str =
    include_str!("../../../../../tests/fixtures/prompt_capture/python_golden.json");

fn object_field<'a>(value: &'a JsonValue, field: &str) -> Option<&'a JsonValue> {
    let JsonValue::Object(object) = value else {
        return None;
    };
    object
        .0
        .iter()
        .rev()
        .find_map(|(key, value)| key.equals_text(field).then_some(value))
}

fn array(value: &JsonValue) -> Option<&[JsonValue]> {
    match value {
        JsonValue::Array(array) => Some(&array.0),
        _ => None,
    }
}

fn string(value: &JsonValue) -> Option<&JsonString> {
    match value {
        JsonValue::String(value) => Some(value),
        _ => None,
    }
}

fn text_field<'a>(value: &'a JsonValue, field: &str) -> &'a JsonString {
    string(object_field(value, field).expect("fixture string field exists"))
        .expect("fixture field is a JSON string")
}

fn canonical(value: &JsonValue) -> Vec<u8> {
    canonical_json_ascii_bytes(value).expect("fixture value has Python-compatible ASCII JSON")
}

#[test]
fn default_redaction_matches_frozen_cpython_cases_including_surrogates() {
    let golden = parse_json(GOLDEN).expect("frozen CPython prompt-capture corpus parses");
    let redactions = array(object_field(&golden, "redactions").expect("redaction cases exist"))
        .expect("redaction cases are an array");

    for case in redactions {
        let name = text_field(case, "name")
            .to_text()
            .expect("redaction case name is valid text");
        let input = text_field(case, "input");
        let expected = text_field(case, "output");
        let actual = JsonValue::String(redact_sensitive_text(input));
        assert_eq!(
            canonical(&actual),
            canonical(&JsonValue::String(expected.clone())),
            "redaction case {name}"
        );
    }
}
