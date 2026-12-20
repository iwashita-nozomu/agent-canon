// @dependency-start
// contract implementation
// responsibility Parses the official Codex PostToolUse envelope for hook handlers.
// downstream implementation ./hook_dispatcher.rs classifies managed projection output.
// downstream implementation ./subagent_selection.rs records unverified collaboration outcomes.
// @dependency-end
//! Shared parsing for the official Codex PostToolUse input envelope.

use crate::python_json::{JsonString, JsonValue};

const MANAGED_EXECUTION_SELECTOR: &str = "run-managed-experiment";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PostToolUseInputError {
    InvalidEnvelope,
}

/// Selected fields from one official PostToolUse event.
pub struct PostToolUseInput<'a> {
    pub tool_name: &'a JsonString,
    pub tool_input: &'a JsonValue,
    pub tool_response: &'a JsonString,
}

impl<'a> PostToolUseInput<'a> {
    /// Parse required event fields while allowing Codex's additional common metadata.
    pub fn parse(payload: &'a JsonValue) -> Result<Self, PostToolUseInputError> {
        if string_field(payload, "hook_event_name")
            .is_none_or(|event| !event.equals_text("PostToolUse"))
        {
            return Err(PostToolUseInputError::InvalidEnvelope);
        }
        let tool_name =
            string_field(payload, "tool_name").ok_or(PostToolUseInputError::InvalidEnvelope)?;
        let tool_input = object_field(payload, "tool_input")
            .filter(|value| matches!(value, JsonValue::Object(_)))
            .ok_or(PostToolUseInputError::InvalidEnvelope)?;
        let tool_response =
            string_field(payload, "tool_response").ok_or(PostToolUseInputError::InvalidEnvelope)?;
        Ok(Self {
            tool_name,
            tool_input,
            tool_response,
        })
    }

    /// Return whether Bash invoked AgentCanon's managed execution producer.
    pub fn invokes_managed_execution(&self) -> bool {
        if !self.tool_name.equals_text("Bash") {
            return false;
        }
        let Some(command) = string_field(self.tool_input, "command").and_then(JsonString::to_text)
        else {
            return false;
        };
        let Ok(words) = shell_words(&command) else {
            return false;
        };
        words.windows(2).any(|pair| {
            (pair[0] == "agent-canon" || pair[0].ends_with("/agent-canon"))
                && pair[1] == MANAGED_EXECUTION_SELECTOR
        })
    }

    pub fn response_text(&self) -> Option<String> {
        self.tool_response.to_text()
    }
}

fn object_field<'a>(value: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    let JsonValue::Object(object) = value else {
        return None;
    };
    object
        .0
        .iter()
        .rev()
        .find_map(|(candidate, value)| candidate.equals_text(name).then_some(value))
}

fn string_field<'a>(value: &'a JsonValue, name: &str) -> Option<&'a JsonString> {
    match object_field(value, name)? {
        JsonValue::String(value) => Some(value),
        _ => None,
    }
}

fn shell_words(value: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars().peekable();
    let mut quote = None;
    let mut started = false;
    while let Some(character) = chars.next() {
        match quote {
            Some('\'') => {
                if character == '\'' {
                    quote = None;
                } else {
                    current.push(character);
                }
            }
            Some('"') => match character {
                '"' => quote = None,
                '\\' => {
                    let Some(next) = chars.next() else {
                        return Err("No escaped character".to_owned());
                    };
                    if next == '"' {
                        current.push(next);
                    } else {
                        current.push('\\');
                        current.push(next);
                    }
                }
                _ => current.push(character),
            },
            Some(_) => unreachable!("quote state is set only to a single or double quote"),
            None => match character {
                '\'' | '"' => {
                    quote = Some(character);
                    started = true;
                }
                '\\' => {
                    let Some(next) = chars.next() else {
                        return Err("No escaped character".to_owned());
                    };
                    if next != '\n' {
                        current.push(next);
                    }
                    started = true;
                }
                character if character.is_whitespace() => {
                    if started {
                        words.push(std::mem::take(&mut current));
                        started = false;
                    }
                }
                _ => {
                    current.push(character);
                    started = true;
                }
            },
        }
    }
    if quote.is_some() {
        return Err("No closing quotation".to_owned());
    }
    if started {
        words.push(current);
    }
    Ok(words)
}
