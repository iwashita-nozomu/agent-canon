// @dependency-start
// contract implementation
// responsibility Validates Codex PostToolUse envelopes for passive observations.
// downstream implementation ./hook_dispatcher.rs records passive tool observations.
// downstream implementation ./subagent_selection.rs records collaboration outcomes.
// @dependency-end
//! Validates the official Codex PostToolUse envelope for passive telemetry.
use crate::python_json::JsonValue;

pub struct PostToolUseInput;

impl PostToolUseInput {
    pub fn parse(payload: &JsonValue) -> Result<Self, &'static str> {
        let JsonValue::Object(fields) = payload else {
            return Err("invalid PostToolUse envelope");
        };
        let field = |name: &str| {
            fields
                .0
                .iter()
                .rev()
                .find_map(|(key, val)| key.equals_text(name).then_some(val))
        };
        let is_string = |value: Option<&JsonValue>| matches!(value, Some(JsonValue::String(_)));
        if !matches!(field("hook_event_name"), Some(JsonValue::String(value)) if value.equals_text("PostToolUse"))
            || !is_string(field("tool_name"))
            || !matches!(field("tool_input"), Some(JsonValue::Object(_)))
            || !is_string(field("tool_response"))
        {
            return Err("invalid PostToolUse envelope");
        }
        Ok(Self)
    }
}
