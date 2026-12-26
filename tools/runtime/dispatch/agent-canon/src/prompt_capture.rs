// @dependency-start
// contract implementation
// responsibility Redacts historical prompt excerpts during Eval validation.
// upstream implementation ./python_json.rs owns Python-compatible strings and JSON values.
// downstream implementation ../tests/prompt_capture_native.rs checks frozen CPython 3.12.3 results.
// downstream implementation eval_accumulation_check.rs validates redacted behavior-event excerpts
// downstream reference ../../../../../tests/fixtures/prompt_capture/python_golden.json freezes old capture and redaction inputs/results.
// @dependency-end
//! Prompt redaction for archived evidence.

const PYTHON_15_WORD_CHAR: &str = r"[\p{Age:15.0}&&[\pL\pN_]]";
use crate::python_json::JsonString;
use regex::Regex;
use std::sync::LazyLock;

const REDACTED_SECRET: &str = "[REDACTED_SECRET]";

static SECRET_BODY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"-----BEGIN (RSA |DSA |EC |OPENSSH |)PRIVATE KEY-----|AKIA[0-9A-Z]{16}|gh[pousr]_[A-Za-z0-9_]{30,}|sk-[A-Za-z0-9_-]{32,}",
    )
    .expect("static prompt redaction body pattern is valid")
});
static PYTHON_15_WORD_CHAR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(PYTHON_15_WORD_CHAR).expect("shared Python Unicode 15 word class is valid")
});

/// Redact the fixed default secret patterns without encoding the input string.
/// Lone surrogate code points are retained and act as non-word boundaries.
pub fn redact_sensitive_text(text: &JsonString) -> JsonString {
    let mut output = Vec::with_capacity(text.0.len());
    let mut valid_run = String::new();

    for &codepoint in &text.0 {
        if let Some(character) = char::from_u32(codepoint) {
            valid_run.push(character);
        } else {
            append_redacted_run(&valid_run, &mut output);
            valid_run.clear();
            output.push(codepoint);
        }
    }
    append_redacted_run(&valid_run, &mut output);
    JsonString(output)
}

fn append_redacted_run(value: &str, output: &mut Vec<u32>) {
    let mut output_offset = 0;
    let mut search_offset = 0;

    while let Some(candidate) = SECRET_BODY_RE.find_at(value, search_offset) {
        let body = candidate.as_str();
        let body_end = if body.starts_with("-----BEGIN ") {
            candidate.end()
        } else {
            if !has_python_15_left_boundary(value, candidate.start()) {
                search_offset = candidate.start() + 1;
                continue;
            }
            let Some(end) = secret_body_end(value, candidate.start(), candidate.end(), body) else {
                search_offset = candidate.start() + 1;
                continue;
            };
            end
        };

        output.extend(
            value[output_offset..candidate.start()]
                .chars()
                .map(u32::from),
        );
        output.extend(REDACTED_SECRET.chars().map(u32::from));
        output_offset = body_end;
        // Python's \b is zero-width. Resume at the body end so this same
        // boundary can establish the next adjacent secret match.
        search_offset = body_end;
    }

    output.extend(value[output_offset..].chars().map(u32::from));
}

fn secret_body_end(value: &str, start: usize, greedy_end: usize, body: &str) -> Option<usize> {
    if body.starts_with("sk-") {
        let minimum_end = start + "sk-".len() + 32;
        let mut end = greedy_end;
        while end >= minimum_end {
            if has_python_15_right_boundary(value, end) {
                return Some(end);
            }
            // The OpenAI-style body alphabet is ASCII, so each regex
            // backtracking step moves one byte and one code point.
            end -= 1;
        }
        None
    } else if has_python_15_right_boundary(value, greedy_end) {
        Some(greedy_end)
    } else {
        None
    }
}

fn has_python_15_left_boundary(value: &str, index: usize) -> bool {
    let previous = value[..index].chars().next_back();
    let first = value[index..].chars().next();
    is_python_15_word_char(previous) != is_python_15_word_char(first)
}

fn has_python_15_right_boundary(value: &str, index: usize) -> bool {
    let previous = value[..index].chars().next_back();
    let next = value[index..].chars().next();
    is_python_15_word_char(previous) != is_python_15_word_char(next)
}

fn is_python_15_word_char(character: Option<char>) -> bool {
    let Some(character) = character else {
        return false;
    };
    let mut buffer = [0; 4];
    PYTHON_15_WORD_CHAR_RE.is_match(character.encode_utf8(&mut buffer))
}
