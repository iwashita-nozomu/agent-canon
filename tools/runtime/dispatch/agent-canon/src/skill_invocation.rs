// @dependency-start
// contract implementation
// responsibility Classifies public Skill references as explicit requests, ordinary mentions, or declined mentions.
// upstream design ../../../../../agents/skills/README.md defines the `$skill-name` invocation syntax.
// upstream implementation ./python_json.rs owns Python-compatible prompt strings.
// downstream implementation ./catalog/skill_routes.rs selects explicitly requested Skills.
// downstream implementation ./prompt_classifier.rs separates requested Skills from inferred candidates.
// @dependency-end
//! Shared recognition of explicit public Skill requests and plain references.

use crate::python_json::JsonString;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SkillReferences {
    pub requested: Vec<String>,
    pub mentioned: Vec<String>,
    pub declined: Vec<String>,
}

/// Match catalog Skill IDs in prompt text without treating plain names as requests.
pub fn classify_skill_references(prompt: &JsonString, catalog_ids: &[String]) -> SkillReferences {
    let text = prompt_text(prompt);
    let folded = text.to_ascii_lowercase();
    let mut references = SkillReferences::default();

    for skill in catalog_ids {
        if !valid_skill_id(skill) {
            continue;
        }
        let folded_skill = skill.to_ascii_lowercase();
        let mut cursor = 0;
        while let Some(relative_start) = folded[cursor..].find(&folded_skill) {
            let start = cursor + relative_start;
            let end = start + folded_skill.len();
            cursor = end;

            let explicit_start = start
                .checked_sub(1)
                .filter(|index| folded.as_bytes()[*index] == b'$')
                .unwrap_or(start);
            let before = folded[..explicit_start].chars().next_back();
            let after = folded[end..].chars().next();
            if before.is_some_and(is_skill_word_character)
                || after.is_some_and(is_skill_word_character)
            {
                continue;
            }

            push_unique(&mut references.mentioned, skill);
            if is_declined_reference(&folded, start, end) {
                push_unique(&mut references.declined, skill);
            } else if explicit_start < start {
                push_unique(&mut references.requested, skill);
            }
        }
    }
    references
}

/// Remove catalog IDs before phrase inference so a name-only mention is not a candidate.
pub fn strip_catalog_skill_names(prompt: &JsonString, catalog_ids: &[String]) -> JsonString {
    let mut text = prompt_text(prompt).to_ascii_lowercase();
    for skill in catalog_ids {
        if !valid_skill_id(skill) {
            continue;
        }
        let folded_skill = skill.to_ascii_lowercase();
        let mut cursor = 0;
        while let Some(relative_start) = text[cursor..].find(&folded_skill) {
            let start = cursor + relative_start;
            let end = start + folded_skill.len();
            cursor = end;
            let before = text[..start].chars().next_back();
            let after = text[end..].chars().next();
            if before.is_some_and(is_skill_word_character)
                || after.is_some_and(is_skill_word_character)
            {
                continue;
            }
            text.replace_range(start..end, &" ".repeat(folded_skill.len()));
        }
    }
    JsonString::from_text(&text)
}

fn prompt_text(prompt: &JsonString) -> String {
    prompt
        .0
        .iter()
        .map(|codepoint| char::from_u32(*codepoint).unwrap_or('\u{fffd}'))
        .collect()
}

fn valid_skill_id(skill: &str) -> bool {
    let mut bytes = skill.bytes();
    matches!(bytes.next(), Some(b'a'..=b'z'))
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !skill.ends_with('-')
        && !skill.contains("--")
}

fn is_skill_word_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-')
}

fn push_unique(values: &mut Vec<String>, skill: &str) {
    if !values.iter().any(|value| value == skill) {
        values.push(skill.to_owned());
    }
}

fn is_declined_reference(text: &str, start: usize, end: usize) -> bool {
    let prefix_start = text[..start]
        .char_indices()
        .rev()
        .find(|(_, character)| {
            matches!(
                character,
                '\n' | '\r' | '.' | '!' | '?' | ';' | ',' | '，' | '。' | '！' | '？'
            )
        })
        .map_or(0, |(index, character)| index + character.len_utf8());
    let suffix_end = text[end..]
        .char_indices()
        .find(|(_, character)| {
            matches!(
                character,
                '\n' | '\r' | '.' | '!' | '?' | ';' | ',' | '，' | '。' | '！' | '？'
            )
        })
        .map_or(text.len(), |(index, _)| end + index);
    let prefix = text[prefix_start..start].trim_end_matches('$').trim();
    let suffix = text[end..suffix_end].trim();

    let english_prefix = prefix.to_ascii_lowercase();
    for negation in [
        "do not",
        "don't",
        "should not",
        "shouldn't",
        "must not",
        "mustn't",
        "never",
        "avoid",
        "without",
        "no need",
        "not",
    ] {
        if let Some(index) = english_prefix.rfind(negation) {
            let tail = english_prefix[index + negation.len()..].trim();
            if matches!(negation, "avoid" | "without" | "no need")
                || (negation == "not" && tail.is_empty())
                || [
                    "use", "using", "invoke", "invoking", "select", "choose", "activate", "call",
                    "run",
                ]
                .iter()
                .any(|action| contains_word(tail, action))
            {
                return true;
            }
        }
    }

    [
        "使わない",
        "使用しない",
        "起動しない",
        "選ばない",
        "選択しない",
        "呼び出さない",
        "指定しない",
        "不要",
        "不使用",
    ]
    .iter()
    .any(|phrase| prefix.contains(phrase) || suffix.contains(phrase))
}

fn contains_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(start, _)| {
        let end = start + word.len();
        !text[..start]
            .chars()
            .next_back()
            .is_some_and(is_skill_word_character)
            && !text[end..]
                .chars()
                .next()
                .is_some_and(is_skill_word_character)
    })
}
