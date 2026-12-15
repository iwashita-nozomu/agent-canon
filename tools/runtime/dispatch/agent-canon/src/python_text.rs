// @dependency-start
// contract implementation
// responsibility Shares Python-compatible Unicode string and line handling across native callers.
// downstream implementation agent_search.rs preserves Python input validation
// downstream implementation notebook_quality.rs preserves Python notebook text semantics
// downstream implementation classify_path_risk.rs preserves Python changed-path file parsing
// downstream implementation docs.rs preserves documentation line numbering
// downstream implementation lsp_code_analysis.rs preserves lexical import line numbering
// downstream implementation log_surface_inventory.rs preserves log-field source locations
// downstream implementation entrypoint_owner_map.rs preserves instruction line and whitespace semantics
// downstream implementation tool_dispatch.rs shares input trimming
// downstream implementation tool_rejection_preflight.rs directly consumes line splitting
// downstream implementation result_logs/mod.rs shares UTF-8 whitespace handling
// downstream implementation token_footprints.rs preserves Python JSONL line splitting
// downstream implementation historical_skill_usage.rs preserves byte-oriented history splitting
// downstream implementation codex_runtime_summary.rs preserves Python JSONL and subprocess-output line splitting
// @dependency-end

pub fn python_strip(value: &str) -> &str {
    value.trim_matches(is_python_whitespace)
}

pub fn is_python_whitespace(character: char) -> bool {
    character.is_whitespace()
        || matches!(character, '\u{001c}' | '\u{001d}' | '\u{001e}' | '\u{001f}')
}

pub fn python_splitlines(value: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut characters = value.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        if !is_python_line_break(character) {
            continue;
        }
        lines.push(&value[start..index]);
        let mut end = index + character.len_utf8();
        if character == '\r' && characters.peek().is_some_and(|(_, next)| *next == '\n') {
            end += 1;
            characters.next();
        }
        start = end;
    }
    if start < value.len() {
        lines.push(&value[start..]);
    }
    lines
}

/// Split bytes on Python's ASCII byte-line boundaries (`\r`, `\n`, and `\r\n`).
pub(crate) fn python_bytes_splitlines(value: &[u8]) -> Vec<&[u8]> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < value.len() {
        let byte = value[index];
        if byte == b'\r' || byte == b'\n' {
            lines.push(&value[start..index]);
            if byte == b'\r' && value.get(index + 1) == Some(&b'\n') {
                index += 1;
            }
            start = index + 1;
        }
        index += 1;
    }
    if start < value.len() {
        lines.push(&value[start..]);
    }
    lines
}

pub fn is_python_line_break(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r'
            | '\u{000b}'
            | '\u{000c}'
            | '\u{001c}'
            | '\u{001d}'
            | '\u{001e}'
            | '\u{0085}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

#[cfg(test)]
mod tests {
    use super::{python_splitlines, python_strip};

    #[test]
    fn line_boundaries_preserve_empty_lines_and_crlf() {
        for (text, expected) in [
            ("", vec![]),
            ("\n", vec![""]),
            ("\r\n\n", vec!["", ""]),
            ("a\r\nb\rc\n", vec!["a", "b", "c"]),
            ("末尾😀", vec!["末尾😀"]),
        ] {
            assert_eq!(python_splitlines(text), expected, "{text:?}");
        }
        let text = "甲\u{000b}乙\u{000c}丙\u{001c}丁\u{001d}戊\u{001e}己\u{0085}庚\u{2028}辛\u{2029}壬\u{001f}癸";
        assert_eq!(
            python_splitlines(text),
            [
                "甲",
                "乙",
                "丙",
                "丁",
                "戊",
                "己",
                "庚",
                "辛",
                "壬\u{001f}癸"
            ]
        );
    }

    #[test]
    fn unicode_whitespace_trims_edges_and_keeps_content() {
        assert_eq!(
            python_strip("\u{001c}\u{001d}\u{001e}\u{001f}\u{0085}\u{00a0}日本語 😀\u{3000}\r\n"),
            "日本語 😀"
        );
        assert_eq!(python_strip(" \u{200b} "), "\u{200b}");
        assert_eq!(python_strip("\u{001f}\u{3000}"), "");
    }
}
