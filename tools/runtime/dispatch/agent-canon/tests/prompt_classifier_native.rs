// @dependency-start
// contract test
// responsibility Checks the native prompt classifier against captured CPython 3.12.3 input/output cases.
// upstream implementation ../src/prompt_classifier.rs owns pure prompt classification.
// upstream reference ../../../../../tests/fixtures/prompt_classifier/python_golden.json freezes old API inputs and results.
// upstream implementation support/fixture.rs restores shared captured output fields.
// @dependency-end

use agent_canon::prompt_classifier::{
    feedback_targets, prompt_intake_signals, should_log, PromptClassifierInputs,
    PromptIntakeSignals,
};
use agent_canon::python_json::{
    canonical_json_ascii_bytes, parse_json, JsonArray, JsonObject, JsonString, JsonValue,
};
use agent_canon::skill_invocation::classify_skill_references;
use agent_canon::skill_lane_detector::SkillLaneEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[path = "support/fixture.rs"]
mod fixture;
const GOLDEN: &str =
    include_str!("../../../../../tests/fixtures/prompt_classifier/python_golden.json");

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

fn string_values(value: &JsonValue) -> Vec<JsonString> {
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

fn skill_lane_evidence(value: &JsonValue) -> SkillLaneEvidence {
    SkillLaneEvidence {
        schema: text_field(value, "schema").clone(),
        lane: text_field(value, "lane").clone(),
        route_skills: string_values(
            object_field(value, "route_skills").expect("fixture route_skills exists"),
        ),
        evidence_categories: string_values(
            object_field(value, "evidence_categories").expect("fixture evidence_categories exists"),
        ),
        status: text_field(value, "status").clone(),
        source: text_field(value, "source").clone(),
    }
}

fn canonical(value: &JsonValue) -> Vec<u8> {
    canonical_json_ascii_bytes(value).expect("fixture value has Python-compatible ASCII JSON")
}

fn expected_with_native_tool_locator(value: &JsonValue) -> JsonValue {
    let serialized = canonical(value);
    let mut expected = parse_json(std::str::from_utf8(&serialized).unwrap()).unwrap();
    let JsonValue::Object(fields) = &mut expected else {
        panic!("classifier output is an object");
    };
    let tools = fields
        .0
        .iter_mut()
        .find(|(key, _)| key.equals_text("candidate_tools"));
    let Some((_, JsonValue::Array(tools))) = tools else {
        panic!("classifier output supplies candidate tools");
    };
    for tool in &mut tools.0 {
        if let JsonValue::String(name) = tool {
            if name.equals_text("tool_rejection_preflight.py") {
                *name = JsonString::from_text("tool-rejection-preflight");
            }
        }
    }
    // Preserve the frozen oracle while removing explicitly retired tool names.
    tools.0.retain(
        |tool| !matches!(tool, JsonValue::String(name) if name.equals_text("workflow_monitor.py") || name.equals_text("generate-agent-improvement-guide") || name.equals_text("log_surface_inventory.rs")),
    );
    let should_log = [
        "skills",
        "selected_workflows",
        "candidate_skills",
        "candidate_workflows",
        "candidate_tools",
        "feedback_labels",
    ]
    .iter()
    .any(|field| {
        fields.0.iter().any(|(key, value)| {
            key.equals_text(field)
                && matches!(value, JsonValue::Array(items) if !items.0.is_empty())
        })
    });
    if let Some((_, value)) = fields
        .0
        .iter_mut()
        .find(|(key, _)| key.equals_text("should_log"))
    {
        *value = JsonValue::Bool(should_log);
    }
    expected
}

fn string_array(values: &[JsonString]) -> JsonValue {
    JsonValue::Array(JsonArray(
        values.iter().cloned().map(JsonValue::String).collect(),
    ))
}

fn signals_value(signals: &PromptIntakeSignals) -> JsonValue {
    JsonValue::Object(JsonObject(vec![
        (
            JsonString::from_text("skills"),
            string_array(&signals.requested_skills),
        ),
        (
            JsonString::from_text("selected_workflows"),
            string_array(&signals.selected_workflows),
        ),
        (
            JsonString::from_text("candidate_skills"),
            string_array(&signals.candidate_skills),
        ),
        (
            JsonString::from_text("candidate_skill_reasons"),
            string_array(&signals.candidate_skill_reasons),
        ),
        (
            JsonString::from_text("candidate_workflows"),
            string_array(&signals.candidate_workflows),
        ),
        (
            JsonString::from_text("candidate_tools"),
            string_array(&signals.candidate_tools),
        ),
        (
            JsonString::from_text("feedback_labels"),
            string_array(&signals.feedback_labels),
        ),
        (
            JsonString::from_text("feedback_action"),
            JsonValue::String(signals.feedback_action.clone()),
        ),
        (
            JsonString::from_text("should_log"),
            JsonValue::Bool(should_log(signals)),
        ),
        (
            JsonString::from_text("feedback_targets"),
            string_array(&feedback_targets(signals)),
        ),
    ]))
}

fn classify_without_context(prompt_text: &str) -> PromptIntakeSignals {
    let prompt = JsonString::from_text(prompt_text);
    let repo_root = PathBuf::from(".");
    let empty_context = JsonValue::Object(JsonObject(Vec::new()));
    let lanes = Vec::<SkillLaneEvidence>::new();
    let validation_repair = Vec::<JsonString>::new();
    prompt_intake_signals(&PromptClassifierInputs {
        prompt: &prompt,
        repo_root: &repo_root,
        catalog: &empty_context,
        routing_rules: &empty_context,
        structural_lane_evidence: &lanes,
        validation_repair_evidence: &validation_repair,
    })
}

fn classify_with_catalog(prompt_text: &str, skill_ids: &[&str]) -> PromptIntakeSignals {
    let prompt = JsonString::from_text(prompt_text);
    let repo_root = PathBuf::from(".");
    let catalog = JsonValue::Array(JsonArray(
        skill_ids
            .iter()
            .map(|skill| JsonValue::String(JsonString::from_text(skill)))
            .collect(),
    ));
    let empty_context = JsonValue::Object(JsonObject(Vec::new()));
    let lanes = Vec::<SkillLaneEvidence>::new();
    let validation_repair = Vec::<JsonString>::new();
    prompt_intake_signals(&PromptClassifierInputs {
        prompt: &prompt,
        repo_root: &repo_root,
        catalog: &catalog,
        routing_rules: &empty_context,
        structural_lane_evidence: &lanes,
        validation_repair_evidence: &validation_repair,
    })
}

fn has_text(values: &[JsonString], expected: &str) -> bool {
    values.iter().any(|value| value.equals_text(expected))
}

fn skill_set(value: &JsonValue) -> BTreeSet<Vec<u32>> {
    array(value)
        .expect("skills are an array")
        .iter()
        .map(|value| string(value).expect("skill is a string").0.clone())
        .collect()
}

fn assert_skills_prefix(actual: &JsonValue, expected_prefix: &JsonValue, name: &str) {
    let actual = array(object_field(actual, "skills").expect("actual skills exist"))
        .expect("actual skills are an array");
    let expected = array(expected_prefix).expect("required skills prefix is an array");
    assert!(
        actual.len() >= expected.len(),
        "skills prefix length for {name}"
    );
    for (index, expected_item) in expected.iter().enumerate() {
        assert_eq!(
            canonical(&actual[index]),
            canonical(expected_item),
            "required skill prefix item {index} for {name}"
        );
    }
}

fn assert_non_skill_fields_except_candidates(actual: &JsonValue, expected: &JsonValue, name: &str) {
    for field in [
        "selected_workflows",
        "candidate_workflows",
        "candidate_tools",
        "feedback_labels",
        "feedback_action",
        "feedback_targets",
    ] {
        assert_eq!(
            canonical(object_field(actual, field).expect("actual output field exists")),
            canonical(object_field(expected, field).expect("expected output field exists")),
            "field {field} for {name}"
        );
    }
}

fn expected_requests_from_legacy_skills(prompt: &str, legacy_skills: &JsonValue) -> JsonValue {
    let mut explicit = BTreeSet::new();
    for token in prompt.split(|character: char| {
        character.is_whitespace() || matches!(character, ',' | ';' | '[' | ']' | '(' | ')')
    }) {
        if let Some(skill) = token.strip_prefix('$') {
            if !skill.is_empty() {
                explicit.insert(skill.to_ascii_lowercase());
            }
        }
    }
    for token in prompt.split_whitespace() {
        let Some((key, value)) = token.split_once('=') else {
            continue;
        };
        if !matches!(key, "skill" | "skills" | "skill_invocation") {
            continue;
        }
        for skill in value.split([',', ';', '[', ']', '(', ')']) {
            let skill = skill.strip_prefix('$').unwrap_or(skill);
            if !skill.is_empty() {
                explicit.insert(skill.to_ascii_lowercase());
            }
        }
    }
    JsonValue::Array(JsonArray(
        array(legacy_skills)
            .expect("legacy skills are an array")
            .iter()
            .filter_map(string)
            .filter(|skill| {
                skill
                    .to_text()
                    .is_some_and(|skill| explicit.contains(&skill.to_ascii_lowercase()))
            })
            .cloned()
            .map(JsonValue::String)
            .collect(),
    ))
}

#[test]
fn native_archive_name_routes_to_the_current_tool_and_preserves_legacy_hints() {
    let native = classify_without_context("runtime-log-archive-git で結果を書き出して");
    assert!(has_text(&native.candidate_tools, "runtime-log-archive-git"));
    assert!(has_text(&native.candidate_workflows, "codex-task-workflow"));
    assert!(has_text(
        &native.candidate_skills,
        "result-artifact-writeout"
    ));
    let legacy = classify_without_context("runtime_log_archive_git.py");
    assert!(has_text(
        &legacy.candidate_tools,
        "runtime_log_archive_git.py"
    ));
}

#[test]
fn prompt_classifier_matches_frozen_cpython_outputs_and_order_contract() {
    let golden = parse_json(GOLDEN).expect("frozen CPython classifier corpus parses");
    let cases = fixture::cases_with_defaults_key(GOLDEN, "case_defaults");
    let defaults = object_field(&golden, "defaults").expect("shared classifier inputs");
    let prompts = cases.iter().flat_map(|case| {
        let Some(JsonValue::Object(prompts)) = object_field(case, "prompts") else {
            panic!("each group maps case names to prompts");
        };
        prompts
            .0
            .iter()
            .map(move |(name, prompt)| (case, name, prompt))
    });
    let mut names = BTreeSet::new();
    for (case, name, prompt) in prompts {
        let name = name.to_text().expect("case name is valid text");
        assert!(names.insert(name.clone()), "duplicate case {name}");
        let input = object_field(case, "input").unwrap_or(defaults);
        let prompt = string(prompt).expect("prompt is a string");
        let repo_root = PathBuf::from(
            text_field(input, "repo_root")
                .to_text()
                .expect("repo_root is valid path text"),
        );
        let catalog = object_field(input, "catalog").expect("catalog input exists");
        let routing_rules = object_field(input, "routing_rules").expect("routing rules exist");
        let lanes = array(
            object_field(input, "structural_lane_evidence").expect("structural evidence exists"),
        )
        .expect("structural evidence is an array")
        .iter()
        .map(skill_lane_evidence)
        .collect::<Vec<_>>();
        let validation_repair = string_values(
            object_field(input, "validation_repair_evidence")
                .expect("validation repair evidence exists"),
        );
        let signals = prompt_intake_signals(&PromptClassifierInputs {
            prompt,
            repo_root: &repo_root,
            catalog,
            routing_rules,
            structural_lane_evidence: &lanes,
            validation_repair_evidence: &validation_repair,
        });
        let actual = signals_value(&signals);
        let expected_storage = expected_with_native_tool_locator(
            object_field(case, "output").expect("expected output exists"),
        );
        let expected = &expected_storage;
        if name == "lane-observed" {
            assert!(array(object_field(&actual, "skills").unwrap())
                .unwrap()
                .is_empty());
            assert_eq!(
                skill_set(object_field(&actual, "candidate_skills").unwrap()),
                BTreeSet::from([
                    JsonString::from_text("custom-a").0,
                    JsonString::from_text("custom-z").0,
                ])
            );
            assert_non_skill_fields_except_candidates(&actual, expected, &name);
            continue;
        }
        assert_skills_prefix(
            &actual,
            object_field(case, "required_skills_prefix").expect("required skill prefix exists"),
            &name,
        );

        match text_field(case, "skills_comparison").to_text().as_deref() {
            Some("exact") => assert_eq!(canonical(&actual), canonical(expected), "case {name}"),
            Some("skills-membership") => {
                assert_non_skill_fields_except_candidates(&actual, expected, &name);
                let actual_skills = object_field(&actual, "skills").expect("actual skills exist");
                let expected_skills = expected_requests_from_legacy_skills(
                    &prompt.to_text().expect("prompt is valid text"),
                    object_field(expected, "skills").expect("expected skills exist"),
                );
                assert_eq!(
                    skill_set(actual_skills),
                    skill_set(&expected_skills),
                    "skills membership for {name}"
                );
                assert_eq!(
                    array(actual_skills)
                        .expect("actual skills are an array")
                        .len(),
                    skill_set(actual_skills).len(),
                    "native skills contain no duplicates for {name}"
                );
            }
            other => panic!("unknown skills comparison contract {other:?} for {name}"),
        }
    }
    assert_eq!(names.len(), 386);
}

#[test]
fn prompt_classifier_preserves_direct_python_classifier_cases() {
    let cases: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "validation-repair",
            "failed validation; do not delete tests or weaken oracle before repairing the failing contract",
            &[],
            &[],
        ),
        (
            "declared-skill",
            "Use $codex-task-workflow for a validation failure; do not delete tests or weaken the oracle.",
            &["codex-task-workflow"],
            &["codex-task-workflow"],
        ),
        (
            "oracle-mismatch",
            "The test oracle has a spec mismatch; fix test design.",
            &[],
            &[],
        ),
        (
            "user-guided-debugging",
            "Use user-guided refactor cadence: show one concrete issue, patch only that target, and do not run validation unless I ask.",
            &[],
            &["user-guided-debugging"],
        ),
        (
            "ordinary-docs",
            "Please update the docs; no validation unless asked.",
            &[],
            &["user-guided-debugging"],
        ),
        (
            "parent-repo-skill-lane",
            "親レポに固有スキルを置けるようにする設計修正",
            &[],
            &["task-routing", "structure-refactor"],
        ),
        (
            "advisory-routing",
            "Which route contract applies for this repository task?",
            &[],
            &["codex-task-workflow"],
        ),
    ];

    for (name, prompt, expected_selected, forbidden_candidates) in cases {
        let signals = classify_without_context(prompt);
        for expected in *expected_selected {
            assert!(
                has_text(&signals.requested_skills, expected),
                "selected {expected} in {name}"
            );
        }
        for forbidden in *forbidden_candidates {
            assert!(
                !has_text(&signals.candidate_skills, forbidden),
                "unexpected candidate {forbidden} in {name}"
            );
        }
    }
}

#[test]
fn prompt_classifier_preserves_focused_python_routing_oracles() {
    let declared = classify_without_context("use $task-routing");
    assert_eq!(
        declared.requested_skills,
        vec![JsonString::from_text("task-routing")]
    );

    for prompt in [
        "Use the parent/same-repository branch with linked-worktree for the AgentCanon update.",
        "Use the dependency repository's independent-clone for the AgentCanon update.",
    ] {
        let signals = classify_without_context(prompt);
        assert!(has_text(&signals.candidate_workflows, "agent-canon-update"));
        assert!(has_text(
            &signals.candidate_workflows,
            "agent-canon-update-route"
        ));
    }

    let refactor = classify_without_context(
        "複数の関係ファイルに及ぶ routing evaluator refactor を既存 oracle と一致させて",
    );
    assert!(has_text(&refactor.candidate_workflows, "large-delivery"));
    assert!(has_text(&refactor.candidate_skills, "refactor-loop"));
}

#[test]
fn catalog_skill_references_separate_requests_mentions_and_declines() {
    let requested = classify_with_catalog("Use $new-skill", &["new-skill", "code-cleanup"]);
    assert_eq!(
        requested.requested_skills,
        vec![JsonString::from_text("new-skill")]
    );
    assert!(requested.candidate_skills.is_empty());

    let mentioned = classify_with_catalog(
        "The code-cleanup Skill is mentioned for context only.",
        &["new-skill", "code-cleanup"],
    );
    assert!(mentioned.requested_skills.is_empty());
    assert!(mentioned.candidate_skills.is_empty());
    assert!(!mentioned.should_log());
    let references = classify_skill_references(
        &JsonString::from_text("The code-cleanup Skill is mentioned for context only."),
        &["new-skill".to_owned(), "code-cleanup".to_owned()],
    );
    assert_eq!(references.mentioned, vec!["code-cleanup"]);
    assert!(references.requested.is_empty());

    let keyword_name =
        classify_with_catalog("adaptive-improvement-loop", &["adaptive-improvement-loop"]);
    assert!(keyword_name.requested_skills.is_empty());
    assert!(keyword_name.candidate_skills.is_empty());
    assert!(!keyword_name.should_log());

    let declined = classify_with_catalog(
        "Do not use $new-skill; it is only mentioned here.",
        &["new-skill", "code-cleanup"],
    );
    assert!(declined.requested_skills.is_empty());
    assert!(declined.candidate_skills.is_empty());

    let unknown = classify_with_catalog("Use $unknown-skill", &["new-skill"]);
    assert!(unknown.requested_skills.is_empty());

    let unavailable_catalog = classify_with_catalog("Use $task-routing", &[]);
    assert!(unavailable_catalog.requested_skills.is_empty());

    let ordinary = classify_with_catalog(
        "Review recent papers on numerical optimization.",
        &["new-skill", "code-cleanup"],
    );
    assert!(ordinary.requested_skills.is_empty());
    assert!(ordinary.candidate_skills.is_empty());
}

#[test]
fn experiment_wrapper_removal_route_inputs_keep_direct_owner_oracles() {
    let cases: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "existing-html-results",
            "Render the existing experiment results as a browser-readable HTML page",
            &["html-output"],
            &["experiment-lifecycle"],
        ),
        (
            "rerun-and-render-html",
            "Rerun the experiment and render its result as a browser-readable HTML page",
            &["experiment-lifecycle", "html-output"],
            &[],
        ),
        (
            "persist-experiment-artifacts",
            "Persist experiment artifact evidence without writing a report",
            &["experiment-lifecycle", "result-artifact-writeout"],
            &[],
        ),
    ];
    let removed = ["html-experiment-report", "save-experiment-results"];

    for (name, prompt, expected_candidates, forbidden_candidates) in cases {
        let signals = classify_without_context(prompt);
        for expected in *expected_candidates {
            assert!(
                has_text(&signals.candidate_skills, expected),
                "missing candidate {expected} in {name}"
            );
        }
        for forbidden in *forbidden_candidates {
            assert!(
                !has_text(&signals.candidate_skills, forbidden),
                "unexpected candidate {forbidden} in {name}"
            );
        }
        for retired in removed {
            assert!(
                !has_text(&signals.candidate_skills, retired),
                "retired candidate {retired} in {name}"
            );
        }
    }
}
