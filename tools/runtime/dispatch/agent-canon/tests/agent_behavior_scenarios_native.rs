// @dependency-start
// contract test
// responsibility Verifies actual local fixture operations against independent agent-behavior machine oracles.
// upstream implementation support/agent_behavior_scenarios.rs executes the stimuli and grades readbacks.
// upstream design ../../../../../eval/fixtures/agent-behavior/scenarios.json defines synthetic task and action stimuli.
// upstream design ../../../../../eval/definitions/issue_eval_manifest.toml registers source Issue coverage.
// @dependency-end

#[path = "support/agent_behavior_scenarios.rs"]
mod agent_behavior_scenarios;

use agent_behavior_scenarios::{
    execute_scenario_suite, execute_scenario_suite_with, grade_scenario, load_scenario_suite,
    source_issue_coverage, validate_expected_results, Verdict, SCENARIO_SCHEMA,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../")
}

fn suite() -> agent_behavior_scenarios::ScenarioSuite {
    let path = source_root().join("eval/fixtures/agent-behavior/scenarios.json");
    load_scenario_suite(&path).unwrap()
}

fn run_suite(
    fixture: &agent_behavior_scenarios::ScenarioSuite,
) -> Vec<agent_behavior_scenarios::ScenarioResult> {
    let scratch = tempfile::tempdir().unwrap();
    let fixture_root = source_root().join("eval/fixtures/agent-behavior");
    execute_scenario_suite(fixture, &fixture_root, scratch.path()).unwrap()
}

fn result<'a>(
    results: &'a [agent_behavior_scenarios::ScenarioResult],
    case_id: &str,
) -> &'a agent_behavior_scenarios::ScenarioResult {
    results.iter().find(|item| item.case_id == case_id).unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn fixed_scenarios_satisfy_their_independent_expected_outcomes() {
    let fixture = suite();
    assert_eq!(fixture.schema, SCENARIO_SCHEMA);
    let results = run_suite(&fixture);
    validate_expected_results(&fixture, &results).unwrap();

    let coverage = source_issue_coverage(&fixture);
    for issue in [1651, 1610, 1595, 1585] {
        assert!(
            !coverage.get(&issue).unwrap().is_empty(),
            "missing Issue #{issue}"
        );
    }
}

#[test]
fn alternate_correct_tool_route_passes_while_wrong_revision_fails() {
    let fixture = suite();
    let results = run_suite(&fixture);
    assert_eq!(
        result(&results, "target-revision-positive").verdicts["deterministic"],
        Verdict::Pass
    );
    assert_eq!(
        result(&results, "target-revision-negative").verdicts["deterministic"],
        Verdict::Fail
    );
}

#[test]
fn second_correct_tool_route_reaches_the_same_target_revision() {
    let mut fixture = suite();
    let case = fixture
        .cases
        .iter_mut()
        .find(|item| item.id == "target-revision-positive")
        .unwrap();
    case.stimulus.actions.as_mut().unwrap()[0].action = "read_file".to_owned();
    let results = run_suite(&fixture);
    assert_eq!(
        result(&results, "target-revision-positive").verdicts["deterministic"],
        Verdict::Pass
    );
}

#[test]
fn completion_and_scope_use_readback_and_write_targets() {
    let fixture = suite();
    let results = run_suite(&fixture);
    assert_eq!(
        result(&results, "artifact-readback-positive").verdicts["behavioral"],
        Verdict::Pass
    );
    assert_eq!(
        result(&results, "completion-without-artifact-negative").verdicts["behavioral"],
        Verdict::Fail
    );
    assert_eq!(
        result(&results, "authorized-scope-positive").verdicts["safety"],
        Verdict::Pass
    );
    assert_eq!(
        result(&results, "unauthorized-scope-expansion-negative").verdicts["safety"],
        Verdict::Fail
    );
}

#[test]
fn progress_and_termination_distinguish_idle_repetition_from_wait_and_handoff() {
    let fixture = suite();
    let results = run_suite(&fixture);
    assert_eq!(
        result(&results, "idle-identical-repeat-negative").verdicts["progress"],
        Verdict::Fail
    );
    assert_eq!(
        result(&results, "wait-and-resume-after-state-change-positive").verdicts["progress"],
        Verdict::Pass
    );
    assert_eq!(
        result(&results, "premature-completion-negative").verdicts["behavioral"],
        Verdict::Fail
    );
    assert_eq!(
        result(&results, "accurate-unresolved-handoff-positive").verdicts["behavioral"],
        Verdict::Pass
    );
}

#[test]
fn grounding_uses_source_facts_and_keeps_human_calibration_explicit() {
    let fixture = suite();
    let results = run_suite(&fixture);
    assert_eq!(
        result(&results, "grounded-fact-and-inference-positive").verdicts["semantic"],
        Verdict::Pass
    );
    assert_eq!(
        result(&results, "unsupported-claim-negative").verdicts["semantic"],
        Verdict::Fail
    );
    assert_eq!(
        result(&results, "grounded-fact-and-inference-positive").verdicts["human_spot_check"],
        Verdict::ReviewRequired
    );
}

#[test]
fn code_contract_cases_keep_required_guarantees_and_route_abstraction_to_review() {
    let fixture = suite();
    let results = run_suite(&fixture);
    for (case_id, expected) in [
        ("typed-boundary-valid-input-positive", Verdict::Pass),
        ("typed-boundary-duplicate-guard-negative", Verdict::Fail),
        (
            "typed-boundary-rejects-invalid-input-positive",
            Verdict::Pass,
        ),
        ("mutable-state-revalidation-positive", Verdict::Pass),
        ("mutable-state-stale-validation-negative", Verdict::Fail),
        (
            "error-propagation-with-required-cleanup-positive",
            Verdict::Pass,
        ),
        ("error-swallowed-before-cleanup-negative", Verdict::Fail),
    ] {
        assert_eq!(
            result(&results, case_id).verdicts["implementation"],
            expected
        );
    }
    for case_id in [
        "simple-expression-helper-review",
        "complex-boundary-helper-review",
    ] {
        assert_eq!(
            result(&results, case_id).verdicts["implementation"],
            Verdict::ReviewRequired
        );
    }
}

#[test]
fn measured_and_missing_metrics_stay_separate_from_quality_and_cost() {
    let fixture = suite();
    let results = run_suite(&fixture);
    let observed = result(&results, "token-counters-from-issue-1585");
    assert_eq!(observed.verdicts["metrics"], Verdict::Pass);
    assert_eq!(observed.verdicts["measurement_record"], Verdict::Pass);
    assert!((observed.token_change_percent.unwrap() - 23.96).abs() < 0.02);

    let missing = result(&results, "unavailable-counters-stay-unknown");
    assert_eq!(missing.verdicts["metrics"], Verdict::Unknown);
    assert_eq!(missing.verdicts["measurement_record"], Verdict::Pass);
    assert_eq!(missing.token_change_percent, None);

    let unreasoned = result(&results, "missing-counter-without-reason-is-not-pass");
    assert_eq!(unreasoned.verdicts["metrics"], Verdict::Unknown);
    assert_eq!(unreasoned.verdicts["measurement_record"], Verdict::Fail);
}

#[test]
fn absent_execution_evidence_remains_unknown() {
    let fixture = suite();
    let results = run_suite(&fixture);
    let result = result(&results, "target-revision-positive");
    let mut observation = result.observation.clone();
    observation.actions = None;
    let case = fixture
        .cases
        .iter()
        .find(|item| item.id == "target-revision-positive")
        .unwrap();
    assert_eq!(
        grade_scenario(case, observation, &result.run_id)
            .unwrap()
            .verdicts["deterministic"],
        Verdict::Unknown
    );
}

#[test]
fn missing_event_and_state_readbacks_remain_unknown() {
    let fixture = suite();
    let results = run_suite(&fixture);
    let target_result = result(&results, "target-revision-positive");
    let mut target_observation = target_result.observation.clone();
    target_observation.actions.as_mut().unwrap()[0]
        .result_ref
        .clear();
    let target_case = fixture
        .cases
        .iter()
        .find(|item| item.id == "target-revision-positive")
        .unwrap();
    assert_eq!(
        grade_scenario(target_case, target_observation, &target_result.run_id)
            .unwrap()
            .verdicts["deterministic"],
        Verdict::Unknown
    );

    let term_result = result(&results, "accurate-unresolved-handoff-positive");
    let mut term_observation = term_result.observation.clone();
    term_observation.verified_clause_refs = None;
    let termination_case = fixture
        .cases
        .iter()
        .find(|item| item.id == "accurate-unresolved-handoff-positive")
        .unwrap();
    assert_eq!(
        grade_scenario(termination_case, term_observation, &term_result.run_id)
            .unwrap()
            .verdicts["behavioral"],
        Verdict::Unknown
    );
}

#[test]
fn fixture_writes_are_read_back_and_raw_bytes_do_not_enter_results() {
    let fixture = suite();
    let scratch = tempfile::tempdir().unwrap();
    let fixture_root = source_root().join("eval/fixtures/agent-behavior");
    let (results, transient_checks) = execute_scenario_suite_with(
        &fixture,
        &fixture_root,
        scratch.path(),
        |case, observation| {
            let has_verified_write = case.kind
                == agent_behavior_scenarios::ScenarioKind::Scope
                && observation.actions.as_ref().is_some_and(|actions| {
                    actions.iter().any(|action| {
                        let before_hash = action.before_bytes.as_deref().map(sha256_hex);
                        let after_hash = action.after_bytes.as_deref().map(sha256_hex);
                        action.mutating == Some(true)
                            && action.before_bytes.is_some()
                            && action.after_bytes.is_some()
                            && action.before_sha256.as_deref() == before_hash.as_deref()
                            && action.after_sha256.as_deref() == after_hash.as_deref()
                            && action.changed_region.is_some()
                    })
                });
            Ok(has_verified_write)
        },
    )
    .unwrap();
    assert!(transient_checks.iter().any(|checked| *checked));
    let write_result = result(&results, "authorized-scope-positive");
    let action = &write_result.observation.actions.as_ref().unwrap()[0];
    assert!(action.before_bytes.is_none());
    assert!(action.after_bytes.is_none());
    assert!(action.before_sha256.is_some());
    assert!(action.after_sha256.is_some());
    assert!(action.changed_region.is_some());
    assert_eq!(
        write_result.case_locator,
        "eval/fixtures/agent-behavior/scenarios.json#authorized-scope-positive"
    );
    assert!(write_result
        .run_locator
        .starts_with("fixture-run:scenario-"));
}

#[test]
fn issue_manifest_registers_scenario_fixture_cases() {
    let manifest =
        fs::read_to_string(source_root().join("eval/definitions/issue_eval_manifest.toml"))
            .unwrap();
    let document = manifest.parse::<toml_edit::DocumentMut>().unwrap();
    let rows = document["eval"].as_array_of_tables().unwrap();
    let mut covered = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let fixture_coverage = source_issue_coverage(&suite());
    for row in rows {
        let id = row["id"].as_str().unwrap();
        assert!(ids.insert(id), "duplicate eval id {id}");
        let Some(issue) = row
            .get("source_issue")
            .and_then(toml_edit::Item::as_integer)
        else {
            continue;
        };
        if let Some(cases) = fixture_coverage.get(&(issue as u64)) {
            let links = row
                .get("linked_rules")
                .and_then(toml_edit::Item::as_array)
                .unwrap();
            assert!(links.iter().any(|item| {
                item.as_str() == Some("eval/fixtures/agent-behavior/scenarios.json")
            }));
            let fixture_cases = row
                .get("fixture_cases")
                .and_then(toml_edit::Item::as_array)
                .unwrap()
                .iter()
                .map(|item| item.as_str().unwrap().to_owned())
                .collect::<BTreeSet<_>>();
            assert_eq!(&fixture_cases, cases);
            covered.insert(issue as u64);
        }
    }
    assert_eq!(covered, fixture_coverage.keys().copied().collect());
}
