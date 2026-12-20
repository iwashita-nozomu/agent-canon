// @dependency-start
// contract test
// responsibility Distinguishes explicit requests and suggestions from observed usage.
// upstream implementation ../src/behavior_event_assembly.rs owns typed assembly and event identity.
// @dependency-end

use agent_canon::behavior_event_assembly::{
    assemble_behavior_event, FinalHandlerResult, HookInvocationParts,
};
use agent_canon::prompt_classifier::PromptClassifierInputs;
use agent_canon::python_json::{JsonObject, JsonString, JsonValue};
use agent_canon::workflow_context::WorkflowContext;
use std::path::PathBuf;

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

fn string_list(value: &JsonValue) -> Vec<JsonString> {
    array(value)
        .expect("fixture string list is an array")
        .iter()
        .map(|value| {
            string(value)
                .expect("fixture string list contains strings")
                .clone()
        })
        .collect()
}

fn empty_object() -> JsonValue {
    JsonValue::Object(JsonObject(Vec::new()))
}

#[test]
fn behavior_event_separates_requested_and_inferred_skills_from_unobserved_use() {
    let prompt =
        JsonString::from_text("Use $new-skill; diagnose failure; code-cleanup is only mentioned.");
    let catalog = JsonValue::Array(agent_canon::python_json::JsonArray(vec![
        JsonValue::String(JsonString::from_text("new-skill")),
        JsonValue::String(JsonString::from_text("code-cleanup")),
        JsonValue::String(JsonString::from_text("dependency-analysis")),
    ]));
    let empty = empty_object();
    let lanes = Vec::new();
    let validation = Vec::new();
    let root = PathBuf::from("root");
    let classifier_rules = PromptClassifierInputs {
        prompt: &prompt,
        repo_root: &root,
        catalog: &catalog,
        routing_rules: &empty,
        structural_lane_evidence: &lanes,
        validation_repair_evidence: &validation,
    };
    let payload = JsonValue::Object(JsonObject(vec![(
        JsonString::from_text("prompt"),
        JsonValue::String(prompt.clone()),
    )]));
    let context = WorkflowContext::default();
    let parts = HookInvocationParts {
        hook_event_name: JsonString::from_text("UserPromptSubmit"),
        hook_invocation_id: JsonString::from_text("skill-attribution"),
        hook_payload: Some(&payload),
        payload_status: JsonString::from_text("parsed"),
        handler_result: FinalHandlerResult::default(),
        classifier_rules: Some(&classifier_rules),
        tool_selection: None,
        subagent_selection: None,
        workflow_context: &context,
        payload_fingerprint: JsonString::default(),
        timestamp: JsonString::from_text("2026-12-17T00:00:00Z"),
        root: root.clone(),
        hook_log_namespace: JsonString::from_text("test"),
        report_dir: None,
    };

    let event = assemble_behavior_event(&parts).expect("prompt event assembles");
    let value = event.as_json_value();
    assert_eq!(
        array(object_field(value, "skills").expect("observed skills exist"))
            .expect("observed skills are an array")
            .len(),
        0
    );
    assert_eq!(
        string_list(object_field(value, "selected_skills").expect("requests exist")),
        vec![JsonString::from_text("new-skill")]
    );
    assert_eq!(
        string_list(object_field(value, "candidate_skills").expect("candidates exist")),
        vec![JsonString::from_text("dependency-analysis")]
    );
    assert_eq!(
        text_field(value, "skill_selection_kind")
            .to_text()
            .as_deref(),
        Some("requested_skill")
    );
    assert_eq!(
        text_field(value, "skill_observation_status")
            .to_text()
            .as_deref(),
        Some("unknown")
    );
}
