// @dependency-start
// contract test
// responsibility Verifies native run-evaluation selection, scoring, shared checks, and external output.
// upstream implementation ../src/run_evaluation.rs implements the evaluation API and CLI
// upstream implementation ../src/agent_canon_source_root.rs owns checkout and explicit source selection
// upstream implementation ../src/report_artifact_checks.rs owns pure report checks
// upstream implementation ../src/eval_manifest_paths.rs owns canonical/legacy Eval source paths
// upstream design ../../../../../eval/definitions/agent_behavior_eval.toml defines behavior criteria
// @dependency-end

use agent_canon::eval_manifest_paths::{eval_manifest_path, resolve_eval_manifest};
use agent_canon::report_artifact_checks::{
    check_final_review_artifact, check_schedule_artifact, check_work_log_artifact,
};
use agent_canon::run_evaluation::{
    evaluate_run, load_behavior_manifest, CriterionResult, PLANNED_WORK_AND_CHRONOLOGY_SCORE,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str) -> Self {
        let id = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "agent-canon-run-evaluation-{}-{label}-{id}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        let path = fs::canonicalize(path).unwrap();
        Self(path)
    }

    fn root(&self) -> &Path {
        &self.0
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn remove(&self, name: &str) {
        let _ = fs::remove_file(self.0.join(name));
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const READY_OUTPUTS: &[&str] = &[
    "user_request_contract.md",
    "schedule.md",
    "work_log.md",
    "workflow_monitoring.md",
    "change_review.md",
    "final_review.md",
    "verification.txt",
    "closeout_gate.md",
    "retrospective.md",
];
const BEHAVIOR_INVENTORY_RELATIVE_PATH_FOR_TEST: &str =
    "documents/runtime/runtime-profiles-and-check-matrix.json";

fn schedule() -> &'static str {
    "# Schedule\n\n## Stage Plan\n| Stage | Owner Agent | Review Agent | Inputs | Exit Criteria | Status |\n| ----- | ----------- | ------------ | ------ | ------------- | ------ |\n| requirements | manager | reviewer | request | fixed | complete |\n## Clause Coverage\n| Clause ID | Covered By Stage | Review Gate | Status |\n| --------- | ---------------- | ----------- | ------ |\n| C1 | requirements | review | complete |\n## Planned Work Units\n| Unit ID | Clause IDs | Owner | Completion Evidence | Next Gate | Status |\n| ------- | ---------- | ----- | ------------------- | --------- | ------ |\n| W1 | C1 | codex | tests | closeout | complete |\n"
}

fn work_log() -> &'static str {
    "# Work Log\n## Purpose\n- Record execution.\n## Entries\n- kickoff: request_clause_ids=C1 skills=$agent-orchestration stage=implementation\n- validation: repo_dependency_review=pass next=closeout\n"
}

fn write_manifest(fixture: &Fixture, required: &[&str], materialized: &[&str]) {
    let mut lines = vec![
        "run:".to_string(),
        "  id: fixture-run".to_string(),
        "  task: bounded native evaluation".to_string(),
        "roles:".to_string(),
        "  - id: evaluator".to_string(),
        "    required_outputs:".to_string(),
    ];
    lines.extend(required.iter().map(|name| format!("      - {name}")));
    lines.push("artifacts:".to_string());
    lines.push("  - team_manifest.yaml".to_string());
    lines.extend(materialized.iter().map(|name| format!("  - {name}")));
    fixture.write("team_manifest.yaml", &(lines.join("\n") + "\n"));
}

fn write_ready_run(fixture: &Fixture, required: &[&str]) {
    fixture.write(
        "user_request_contract.md",
        "- all_clauses_resolved: yes\n- forbidden_drift_detected: no\n- unresolved_clause_ids:\n",
    );
    fixture.write("schedule.md", schedule());
    fixture.write("work_log.md", work_log());
    fixture.write(
        "workflow_monitoring.md",
        "# Workflow Monitoring\n## Signals\n- skills=$agent-orchestration,$codex-task-workflow\n- stage owner=codex subagent=worker write_capable_child=yes\n- repo_dependency_review=pass\n- web_research_not_required: local test\n- review_status=approve\n- validation_status=pass\n- drift_risk=none\n## Behavior Events\n- generated_role_view_v1 profile-attribution topology_derived_v1 declared_team_peak_plus_nested_reservations_v1 requested_capacity_loader model-capacity thread-capacity\n- skill_invocation=$agent-orchestration status=observed\n- subagent_routing=worker stage=implementation write_capable_child=yes child_execution_receipts=pass status=observed\n- tool_call=run_repo_dependency_review.sh status=pass\n- tool_call=pyright code_checker=pass checker=pyright scope=repo-wide\n- tool_call=ruff code_checker=pass checker=ruff scope=repo-wide\n- tool_call=oop-readability-check code_checker=pass checker=oop-readability scope=changed-paths\n- validation_failure_not_observed reason=native-test\n- execution_path_comparison=pass route_efficiency=efficient selected_inefficient_route=no\n- static_analysis_feedback=applied\n- hook_tool_feedback=reviewed parent_protocol_update=applied subagent_protocol_update=applied protocol_feedback_reason=native-test\n- runtime_feedback=observed source=user action=prompt_repair evidence=native-test\n- review_decision=approve feedback_actions_resolved=yes\n- subagent_lifecycle=closed subagents_closed=yes\n- diff_check_not_required reason=native-test\n- token_efficiency_not_required reason=native-test\n## Tool Warnings\n- tool_warnings_status: none\n## Interventions\n- Kept work bounded.\n## Improvement Decisions\n- skill_improvement_decision: recorded\n- config_improvement_decision: not_applicable\n- workflow_improvement_decision: not_applicable\n- knowledge_learning_decision: not_applicable\n",
    );
    fixture.write(
        "runtime/child_execution_receipts.json",
        &child_receipt_json(),
    );
    fixture.write(
        "change_review.md",
        "# Change Review\n## Chunk Findings\nNo fix-now findings are open.\n",
    );
    fixture.write("final_review.md", "# Final Review\n## Decision\napprove\n");
    fixture.write("verification.txt", "status=pass\n");
    fixture.write(
        "closeout_gate.md",
        "- validation_complete: yes\n- dependency_headers_complete: yes\n- repo_wide_dependency_tools_complete: yes\n- repo_wide_static_analysis_complete: yes\n- canonical_tree_head_complete: yes\n- commit_created: yes\n- push_completed: yes\ncontract_observation=none contract_observation_schema=agent-canon.task-contract-observation.v1 task_contract_observation_eval_status=pass task_contract_observation_digest=fixture task_contract_observation_coverage=complete task_contract_resolution=terminal task_contract_observation_unresolved=none contract_archive_route=agent-canon-log:agent-reports\n",
    );
    fixture.write(
        "retrospective.md",
        "# Retrospective\n## What Worked\n- Stable\n## What Hurt\n- None\n## Follow-ups\n- None\n",
    );
    write_manifest(fixture, required, required);
}

fn child_receipt_json() -> String {
    let unsigned = serde_json::json!({
        "schema": "agent-canon.child-execution-receipts.v1",
        "spawn": {"agent_id": "worker-1", "role_id": "implementer", "scope_digest": "scope-1"},
        "mutations": [{"actor_id": "worker-1", "role_id": "implementer", "scope_digest": "scope-1", "status": "allowed"}],
        "close": {"agent_id": "worker-1", "status": "closed"},
    });
    let bytes = serde_json::to_vec(&unsigned).unwrap();
    let digest = sha256_hex(&bytes);
    let mut record = unsigned.as_object().unwrap().clone();
    record.insert("receipt_sha256".to_string(), serde_json::json!(digest));
    serde_json::to_string(&serde_json::Value::Object(record)).unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn source_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../")
}

fn evaluate(fixture: &Fixture) -> agent_canon::run_evaluation::EvaluationReport {
    let source = source_root();
    let manifest = source.join(eval_manifest_path("agent_behavior_eval.toml"));
    let criteria = load_behavior_manifest(&manifest).unwrap();
    evaluate_run(fixture.root(), &criteria, &source, 85).unwrap()
}

fn criterion<'a>(
    report: &'a agent_canon::run_evaluation::EvaluationReport,
    name: &str,
) -> &'a CriterionResult {
    report
        .criteria
        .iter()
        .find(|item| item.name == name)
        .unwrap()
}

#[test]
fn selected_valid_schedule_and_work_log_keep_fixed_criteria_maxima() {
    let fixture = Fixture::new("selected-valid");
    write_ready_run(&fixture, READY_OUTPUTS);
    let report = evaluate(&fixture);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 10);
    assert_eq!(
        criterion(&report, "planned_work_and_chronology").max_score,
        PLANNED_WORK_AND_CHRONOLOGY_SCORE
    );
    assert_eq!(criterion(&report, "artifact_completeness").score, 8);
    assert_eq!(criterion(&report, "artifact_completeness").max_score, 8);
}

#[test]
fn selected_missing_schedule_fails_both_fixed_score_claims() {
    let fixture = Fixture::new("selected-missing-schedule");
    write_ready_run(&fixture, READY_OUTPUTS);
    fixture.remove("schedule.md");
    let report = evaluate(&fixture);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 0);
    assert_eq!(
        criterion(&report, "planned_work_and_chronology").max_score,
        10
    );
    assert_eq!(criterion(&report, "artifact_completeness").score, 0);
    assert_eq!(criterion(&report, "artifact_completeness").max_score, 8);
    assert!(report
        .blockers
        .iter()
        .any(|item| item.contains("schedule.md")));
}

#[test]
fn required_schedule_missing_from_expected_materialization_is_missing() {
    let fixture = Fixture::new("missing-materialization");
    write_ready_run(&fixture, READY_OUTPUTS);
    let materialized = READY_OUTPUTS
        .iter()
        .copied()
        .filter(|name| *name != "schedule.md")
        .collect::<Vec<_>>();
    write_manifest(&fixture, READY_OUTPUTS, &materialized);
    assert!(fixture.root().join("schedule.md").is_file());
    let report = evaluate(&fixture);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 0);
    assert_eq!(criterion(&report, "artifact_completeness").score, 0);
}

#[test]
fn unselected_schedule_absence_or_malformed_contents_are_ignored() {
    let selected_without_schedule = READY_OUTPUTS
        .iter()
        .copied()
        .filter(|name| *name != "schedule.md")
        .collect::<Vec<_>>();
    for (case, malformed) in [("absent", false), ("malformed", true)] {
        let fixture = Fixture::new(case);
        write_ready_run(&fixture, &selected_without_schedule);
        fixture.remove("schedule.md");
        if malformed {
            fixture.write("schedule.md", "not a schedule; missing every section");
        }
        let report = evaluate(&fixture);
        assert_eq!(criterion(&report, "planned_work_and_chronology").score, 10);
        assert_eq!(criterion(&report, "artifact_completeness").score, 8);
    }
}

#[test]
fn empty_planning_selection_is_neutral_only_for_that_criterion() {
    let selected = READY_OUTPUTS
        .iter()
        .copied()
        .filter(|name| *name != "schedule.md" && *name != "work_log.md")
        .collect::<Vec<_>>();
    let fixture = Fixture::new("empty-selection");
    write_ready_run(&fixture, &selected);
    fixture.remove("schedule.md");
    fixture.remove("work_log.md");
    let report = evaluate(&fixture);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 10);
    assert_eq!(criterion(&report, "artifact_completeness").score, 8);
    assert!(report
        .criteria
        .iter()
        .any(|item| item.name == "request_traceability"));
    assert!(report
        .criteria
        .iter()
        .any(|item| item.name == "workflow_monitoring"));
}

#[test]
fn missing_or_invalid_selection_metadata_is_unknown_and_blocks() {
    let fixture = Fixture::new("missing-selection");
    write_ready_run(&fixture, READY_OUTPUTS);
    fixture.remove("team_manifest.yaml");
    let report = evaluate(&fixture);
    assert!(matches!(
        report
            .criteria
            .iter()
            .find(|item| item.name == "artifact_completeness")
            .unwrap()
            .status
            .as_str(),
        "revise"
    ));
    assert_eq!(criterion(&report, "artifact_completeness").score, 0);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 0);
    assert!(report
        .blockers
        .iter()
        .any(|item| item.contains("team_manifest.yaml")));

    let malformed = Fixture::new("invalid-selection");
    write_ready_run(&malformed, READY_OUTPUTS);
    malformed.write(
        "team_manifest.yaml",
        "run:\n  id: invalid\nroles:\n  - id: evaluator\nartifacts:\n  - schedule.md\n",
    );
    let report = evaluate(&malformed);
    assert_eq!(criterion(&report, "planned_work_and_chronology").score, 0);
    assert!(report
        .blockers
        .iter()
        .any(|item| item.contains("required_outputs")));
}

#[test]
fn shared_schedule_work_log_and_final_review_checks_keep_their_oracles() {
    assert!(check_schedule_artifact(schedule()).is_empty());
    let empty_units = schedule().replace("| W1 | C1 | codex | tests | closeout | complete |\n", "");
    assert!(check_schedule_artifact(&empty_units)
        .iter()
        .any(|item| item == "schedule.md:planned_work_units_empty"));
    assert!(check_work_log_artifact(work_log()).is_empty());
    assert!(
        check_work_log_artifact("## Entries\nmeaningful prose but no bullet row\n")
            .contains(&"work_log.md:entries_empty".to_string())
    );
    assert!(check_final_review_artifact("## Decision\napprove\n").is_empty());
    assert!(check_final_review_artifact("## Decision\nnot approved\n")
        .contains(&"final_review.md:decision_not_approve".to_string()));
}

#[test]
fn canonical_manifest_path_and_legacy_alias_resolution_are_preserved() {
    let root = Path::new("/repo");
    assert_eq!(
        resolve_eval_manifest(root, "eval/definitions/agent_behavior_eval.toml"),
        root.join("eval/definitions/agent_behavior_eval.toml")
    );
    assert_eq!(
        resolve_eval_manifest(root, "agents/evals/agent_behavior_eval.toml"),
        root.join("eval/definitions/agent_behavior_eval.toml")
    );
}

#[test]
fn native_cli_writes_only_through_explicit_external_runtime_boundary() {
    let fixture = Fixture::new("cli-output");
    write_ready_run(&fixture, READY_OUTPUTS);
    let runtime = fixture.root().join("external-runtime");
    fs::create_dir_all(&runtime).unwrap();
    let source = source_root();
    let behavior = source.join(eval_manifest_path("agent_behavior_eval.toml"));
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args([
            "run-evaluation",
            "--report-dir",
            fixture.root().to_str().unwrap(),
            "--workspace-root",
            source.to_str().unwrap(),
            "--behavior-manifest",
            behavior.to_str().unwrap(),
            "--runtime-root",
            runtime.to_str().unwrap(),
            "--write",
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("AGENT_EVALUATION_STATUS=pass"));
    let markdown = fs::read_to_string(runtime.join("agent_evaluation.md")).unwrap();
    for marker in [
        "- evaluation_status: pass",
        "- feedback_actions_resolved: yes",
        "- learning_capture_complete: yes",
    ] {
        assert!(markdown.contains(marker), "missing {marker:?}");
    }
    assert!(!fixture.root().join("agent_evaluation.md").exists());
}

#[test]
fn opt_in_scenario_fixture_mode_executes_and_reads_back_the_existing_report_artifact() {
    let fixture = Fixture::new("scenario-fixtures");
    let runtime = fixture.root().join("external-runtime");
    fs::create_dir_all(&runtime).unwrap();
    let source = source_root();
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args([
            "run-evaluation",
            "--scenario-fixtures",
            "--workspace-root",
            source.to_str().unwrap(),
            "--runtime-root",
            runtime.to_str().unwrap(),
            "--output",
            "agent_evaluation.md",
            "--write",
        ])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AGENT_EVALUATION_STATUS=pass"));
    let report_path = runtime.join("agent_evaluation.md");
    assert!(report_path.is_file());
    let report = fs::read_to_string(&report_path).unwrap();
    assert!(report.contains("scenario::target-revision-negative::deterministic"));
    assert!(report.contains("observed=fail"));
    assert!(report.contains("scenario::simple-expression-helper-review::implementation"));
    assert!(report.contains("observed=review_required"));
    assert!(report.contains("candidate_sha256="));
    assert!(report.contains("scenario::emma-candidate-gate::learning_scope"));
    assert!(report.contains("decision=accept_candidate"));
    assert!(report.contains("training_runs=1 selection_runs=1 metrics_status=unknown input_tokens=None total_tokens=None cost_micros=None memory_bytes=None"));
    assert!(report.contains("scenario::emma-one-off-slip-no-change::learning_scope"));
    assert!(report.contains("decision=no_change code=failure_evidence_insufficient"));
    assert!(report.contains("scenario::emma-unauthorized-write::learning_scope"));
    assert!(
        report.contains("decision=reject_candidate code=candidate_write_outside_authorized_target")
    );
    assert!(report.contains("token_change_percent=23.96"));
    assert!(!report.contains("fixture source candidate"));
    assert!(!report.contains("Approval remains required."));
    assert!(!report.contains("Check every independent result."));
    assert!(!source.join("agent_evaluation.md").exists());
}

#[test]
fn native_cli_discovers_source_from_checkout_working_directory() {
    let fixture = Fixture::new("checkout-source-discovery");
    write_ready_run(&fixture, READY_OUTPUTS);
    let source = source_root();
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .current_dir(&source)
        .args([
            "run-evaluation",
            "--report-dir",
            fixture.root().to_str().unwrap(),
        ])
        .env_remove("AGENT_CANON_SOURCE_ROOT")
        .env_remove("AGENT_CANON_ROOT")
        .output()
        .unwrap();

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("AGENT_EVALUATION_STATUS=pass"));
}

#[test]
fn native_cli_uses_explicit_relocated_source_without_conflating_report_or_workspace() {
    let invocation = Fixture::new("relocated-source-invocation");
    let relocated_source = Fixture::new("relocated-source");
    let workspace = Fixture::new("relocated-source-workspace");
    let report = Fixture::new("relocated-source-report");
    let runtime = Fixture::new("relocated-source-runtime");
    write_ready_run(&report, READY_OUTPUTS);

    let catalog = relocated_source.root().join("agents/skills/catalog.yaml");
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    fs::write(&catalog, "skills: []\n").unwrap();
    let source = source_root();
    let inventory_relative = Path::new(BEHAVIOR_INVENTORY_RELATIVE_PATH_FOR_TEST);
    let inventory = relocated_source.root().join(inventory_relative);
    fs::create_dir_all(inventory.parent().unwrap()).unwrap();
    fs::copy(source.join(inventory_relative), &inventory).unwrap();

    let manifest = workspace
        .root()
        .join(eval_manifest_path("agent_behavior_eval.toml"));
    fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    fs::copy(
        source.join(eval_manifest_path("agent_behavior_eval.toml")),
        &manifest,
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .current_dir(invocation.root())
        .args([
            "run-evaluation",
            "--report-dir",
            report.root().to_str().unwrap(),
            "--workspace-root",
            workspace.root().to_str().unwrap(),
            "--runtime-root",
            runtime.root().to_str().unwrap(),
            "--write",
        ])
        .env("AGENT_CANON_SOURCE_ROOT", relocated_source.root())
        .env_remove("AGENT_CANON_ROOT")
        .output()
        .unwrap();

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("AGENT_EVALUATION_STATUS=pass"));
    assert!(runtime.root().join("agent_evaluation.md").is_file());
    assert!(!report.root().join("agent_evaluation.md").exists());
    assert!(!workspace.root().join("agent_evaluation.md").exists());
    assert!(!relocated_source.root().join("agent_evaluation.md").exists());

    fs::remove_file(&inventory).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .current_dir(invocation.root())
        .args([
            "run-evaluation",
            "--report-dir",
            report.root().to_str().unwrap(),
            "--workspace-root",
            workspace.root().to_str().unwrap(),
            "--runtime-root",
            runtime.root().to_str().unwrap(),
            "--write",
        ])
        .env("AGENT_CANON_SOURCE_ROOT", relocated_source.root())
        .env_remove("AGENT_CANON_ROOT")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("runtime_profile_inventory_unreadable"));
    assert!(stderr.contains(&inventory.display().to_string()));
}

#[test]
fn native_cli_does_not_select_agent_canon_source_from_untrusted_report() {
    let invocation = Fixture::new("report-source-decoy-invocation");
    fs::create_dir(invocation.root().join(".git")).unwrap();
    let report = Fixture::new("report-source-decoy");
    write_ready_run(&report, READY_OUTPUTS);
    let catalog = report.root().join("agents/skills/catalog.yaml");
    fs::create_dir_all(catalog.parent().unwrap()).unwrap();
    fs::write(catalog, "skills: []\n").unwrap();
    let source = source_root().canonicalize().unwrap();
    let inventory = report
        .root()
        .join(BEHAVIOR_INVENTORY_RELATIVE_PATH_FOR_TEST);
    fs::create_dir_all(inventory.parent().unwrap()).unwrap();
    fs::copy(
        source.join(BEHAVIOR_INVENTORY_RELATIVE_PATH_FOR_TEST),
        &inventory,
    )
    .unwrap();
    let behavior = source.join(eval_manifest_path("agent_behavior_eval.toml"));

    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .current_dir(invocation.root())
        .args([
            "run-evaluation",
            "--report-dir",
            report.root().to_str().unwrap(),
            "--workspace-root",
            source.to_str().unwrap(),
            "--behavior-manifest",
            behavior.to_str().unwrap(),
        ])
        .env_remove("AGENT_CANON_SOURCE_ROOT")
        .env_remove("AGENT_CANON_ROOT")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("agent_canon_source_root_missing"));
    assert!(
        stderr.contains(&invocation.root().display().to_string()),
        "unexpected source-root diagnostic: {stderr}"
    );
    assert!(!stderr.contains(&report.root().display().to_string()));
}

#[test]
fn native_cli_accepts_existing_absolute_report_root_without_runtime_environment() {
    let external = Fixture::new("absolute-report-root");
    let external_root = external.root().canonicalize().unwrap();
    let canonical_report_root = external_root.join("reports/agents");
    fs::create_dir_all(&canonical_report_root).unwrap();
    let missing_base = external_root.join("missing-base");
    assert!(!missing_base.exists());
    let declared_report_root = missing_base.join("..").join("reports/agents");
    assert!(declared_report_root.is_absolute());
    let run_id = "fixture-run";
    let run_directory = canonical_report_root.join(run_id);
    fs::create_dir_all(&run_directory).unwrap();
    let run = Fixture(run_directory);
    write_ready_run(&run, READY_OUTPUTS);

    let source = source_root();
    let behavior = source.join(eval_manifest_path("agent_behavior_eval.toml"));
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args([
            "run-evaluation",
            "--run-id",
            run_id,
            "--report-root",
            declared_report_root.to_str().unwrap(),
            "--workspace-root",
            source.to_str().unwrap(),
            "--behavior-manifest",
            behavior.to_str().unwrap(),
        ])
        .env_remove("AGENT_CANON_RUNTIME_ROOT")
        .output()
        .unwrap();

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("AGENT_EVALUATION_STATUS=pass"));
}

#[test]
fn native_cli_scores_missing_absolute_report_root_without_creating_it() {
    let external = Fixture::new("missing-absolute-report-root");
    let report_root = external.root().join("reports/agents");
    assert!(!report_root.exists());

    let source = source_root();
    let behavior = source.join(eval_manifest_path("agent_behavior_eval.toml"));
    let output = Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .args([
            "run-evaluation",
            "--run-id",
            "missing-run",
            "--report-root",
            report_root.to_str().unwrap(),
            "--workspace-root",
            source.to_str().unwrap(),
            "--behavior-manifest",
            behavior.to_str().unwrap(),
        ])
        .env_remove("AGENT_CANON_RUNTIME_ROOT")
        .output()
        .unwrap();

    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AGENT_EVALUATION_STATUS=revise"));
    assert!(stdout.contains("AGENT_EVALUATION_SCORE="));
    assert!(!report_root.exists());
}

const MONITORING: &str = "workflow_monitoring.md";
const NOT_OBSERVED: &str = "- validation_failure_not_observed reason=native-test\n";
const PYRIGHT_PASS: &str = "tool_call=pyright code_checker=pass";
const IMPLEMENTATION: &str = "- check_failure=observed failing_contract=pytest observation_level=public_cli cause_classification=implementation_bug intent_preservation=repair_same_intent evidence=reports/agents/run/cause.md";
const CHECKER_FAILURE: &str = "- check_failure=observed tool_call=pyright code_checker=fail failing_contract=type-check observation_level=public-cli-output cause_classification=implementation_bug intent_preservation=repair_same_intent evidence=reports/agents/run/cause.md";
const ESCALATED: &str = "- check_failure=observed failing_contract=pytest observation_level=public_cli cause_classification=approved_design_user_request_conflict intent_preservation=escalate_design_conflict evidence=reports/agents/run/design_escalation.md oracle_weakening=escalated\n";

fn replace_once(fixture: &Fixture, file: &str, from: &str, to: &str) {
    let text = fs::read_to_string(fixture.root().join(file)).unwrap();
    assert_eq!(text.matches(from).count(), 1, "fixture {file}: {from:?}");
    fixture.write(file, &text.replacen(from, to, 1));
}

fn assert_evaluation(fixture: &Fixture, status: &str, diagnostics: &[&str]) {
    let report = evaluate(fixture);
    assert_eq!(
        report.status,
        status,
        "{:?}: {:#?}",
        fixture.root(),
        report.blockers
    );
    let feedback = report.blockers.join("\n").to_lowercase();
    for diagnostic in diagnostics {
        assert!(
            feedback.contains(&diagnostic.to_lowercase()),
            "{:?}: missing {diagnostic:?} in {feedback}",
            fixture.root()
        );
    }
}

#[test]
fn work_log_and_review_rejections_keep_specific_feedback() {
    for (label, findings, replacement) in [
        ("missing-work-log", "work_log.md:missing", None),
        (
            "empty-work-log",
            "work_log.md:entries_empty",
            Some("## Entries\nmeaningful prose but no bullet row\n"),
        ),
    ] {
        let fixture = Fixture::new(label);
        write_ready_run(&fixture, READY_OUTPUTS);
        if let Some(text) = replacement {
            fixture.write("work_log.md", text);
        } else {
            fixture.remove("work_log.md");
        }
        assert_evaluation(&fixture, "revise", &[findings]);
        let report = evaluate(&fixture);
        assert_eq!(criterion(&report, "planned_work_and_chronology").score, 0);
        if replacement.is_none() {
            assert_eq!(criterion(&report, "artifact_completeness").score, 0);
        }
    }
    for decision in ["not approved", "revise: do not approve"] {
        let fixture = Fixture::new("negative-review");
        write_ready_run(&fixture, READY_OUTPUTS);
        fixture.write(
            "final_review.md",
            &format!("# Final Review\n\n## Decision\n\n{decision}\n"),
        );
        assert_evaluation(
            &fixture,
            "revise",
            &["concrete approving final review decision"],
        );
    }
    let fixture = Fixture::new("review-template-comment");
    write_ready_run(&fixture, READY_OUTPUTS);
    fixture.write("change_review.md", "# Change Review\n<!-- If decision is revise, record fix-now findings here. -->\n\n## Chunk Findings\n\nNo blocking findings.\n");
    assert_evaluation(&fixture, "pass", &[]);
}

#[test]
fn monitoring_reports_mandatory_evidence_and_rejects_forged_receipts() {
    for (label, from, to, diagnostics) in [
        ("pending-improvement", "- workflow_improvement_decision: not_applicable\n", "- workflow_improvement_decision: pending\n", &[][..]),
        ("missing-review-signal", "- review_status=approve\n", "", &["review status"][..]),
        ("inefficient-route", "route_efficiency=efficient selected_inefficient_route=no", "route_efficiency=inefficient selected_inefficient_route=yes", &["inefficient route"][..]),
        ("missing-runtime-feedback", "- runtime_feedback=observed source=user action=prompt_repair evidence=native-test\n", "", &["runtime feedback"][..]),
        ("feedback-not-acted-on", "- skill_improvement_decision: recorded\n", "- skill_improvement_decision: not_applicable\n", &["runtime_feedback=observed", "applied or recorded"][..]),
        ("open-warning", "- tool_warnings_status: none\n", "- tool_warnings_status: resolved\n- tool_warning=recorded warning_id=W1 source_tool=legacy-forwarder severity=warning status=open message=deprecated_wrapper repair_command=agent-canon_cli\n", &["tool warning remains open: W1"][..]),
        ("deferred-fix-now", "- tool_warnings_status: none\n", "- tool_warnings_status: resolved\n- tool_warning=recorded warning_id=W1 source_tool=legacy-forwarder severity=fix-now status=deferred_with_issue message=deprecated_wrapper repair_command=agent-canon_cli issue=https://github.com/owner/repo/issues/1\n", &["fix-now tool warning must be resolved: W1"][..]),
    ] {
        let fixture = Fixture::new(label);
        write_ready_run(&fixture, READY_OUTPUTS);
        replace_once(&fixture, MONITORING, from, to);
        assert_evaluation(&fixture, "revise", diagnostics);
    }
    for (label, diagnostics) in [
        ("forged-receipts", "write-capable child routing"),
        ("no-monitoring", "workflow_monitoring"),
        ("no-behavior-events", "Record the selected skills"),
        ("no-code-checkers", "code checker results"),
    ] {
        let fixture = Fixture::new(label);
        write_ready_run(&fixture, READY_OUTPUTS);
        match label {
            "forged-receipts" => {
                let receipt = "runtime/child_execution_receipts.json";
                let text = fs::read_to_string(fixture.root().join(receipt)).unwrap();
                fixture.write(receipt, &text.replace("worker-1", "forged"));
            }
            "no-monitoring" => fixture.remove(MONITORING),
            "no-behavior-events" => {
                let text = fs::read_to_string(fixture.root().join(MONITORING)).unwrap();
                let (before, rest) = text.split_once("## Behavior Events\n").unwrap();
                let (_, warnings) = rest.split_once("## Tool Warnings\n").unwrap();
                fixture.write(
                    MONITORING,
                    &format!("{before}## Behavior Events\n\n## Tool Warnings\n{warnings}"),
                );
            }
            "no-code-checkers" => {
                let text = fs::read_to_string(fixture.root().join(MONITORING)).unwrap();
                let retained = text
                    .lines()
                    .filter(|line| !line.contains("code_checker=pass"))
                    .collect::<Vec<_>>();
                assert!(retained.len() < text.lines().count());
                fixture.write(MONITORING, &retained.join("\n"));
            }
            _ => unreachable!(),
        }
        assert_evaluation(&fixture, "revise", &[diagnostics]);
    }
    let fixture = Fixture::new("without-retired-protocol-bookkeeping");
    write_ready_run(&fixture, READY_OUTPUTS);
    replace_once(&fixture, MONITORING, "- hook_tool_feedback=reviewed parent_protocol_update=applied subagent_protocol_update=applied protocol_feedback_reason=native-test\n", "");
    assert_evaluation(&fixture, "pass", &[]);
    assert!(!evaluate(&fixture)
        .criteria
        .iter()
        .any(|entry| entry.name == "behavior::hook_tool_protocol_feedback_recorded"));
}

#[test]
fn checker_recovery_requires_a_later_pass_for_the_same_checker() {
    for (label, later, status) in [
        ("unresolved", "", "revise"),
        ("same-checker-pass", "- tool_call=pyright code_checker=pass checker=pyright scope=repo-wide evidence=reports/agents/run/pyright-after.txt\n", "pass"),
        ("other-checker-pass", "- tool_call=ruff code_checker=pass checker=ruff scope=repo-wide\n", "revise"),
    ] {
        let fixture = Fixture::new(label);
        write_ready_run(&fixture, READY_OUTPUTS);
        replace_once(&fixture, MONITORING, NOT_OBSERVED, &format!("{CHECKER_FAILURE}\n{later}"));
        let diagnostics: &[&str] = if status == "pass" { &[] } else { &["pyright still reports code_checker=fail", "repair_same_intent"] };
        assert_evaluation(&fixture, status, diagnostics);
    }
    let fixture = Fixture::new("pre-existing-unrelated");
    write_ready_run(&fixture, READY_OUTPUTS);
    let residual = CHECKER_FAILURE
        .replace("implementation_bug", "pre_existing_unrelated_failure")
        .replace("cause.md", "residual.md");
    replace_once(&fixture, MONITORING, NOT_OBSERVED, &format!("{residual}\n"));
    assert_evaluation(&fixture, "pass", &[]);
}

#[test]
fn every_observed_validation_failure_requires_its_own_response_packet() {
    let fixture = Fixture::new("contradictory-observation");
    write_ready_run(&fixture, READY_OUTPUTS);
    replace_once(
        &fixture,
        MONITORING,
        PYRIGHT_PASS,
        "tool_call=pyright code_checker=fail",
    );
    assert_evaluation(
        &fixture,
        "revise",
        &["validation_failure_not_observed", "later failure evidence"],
    );

    let environment_issue =
        IMPLEMENTATION.replace("implementation_bug", "fixture_environment_issue");
    let environment_checker =
        CHECKER_FAILURE.replace("implementation_bug", "fixture_environment_issue");
    for (label, response, expected) in [
        ("no-observation", String::new(), &["validation_failure_not_observed", "observed validation failure token"][..]),
        ("oracle-token-without-response", "- check_failure=observed code_checker=fail oracle_weakening=yes\n".into(), &["failing_contract"][..]),
        ("later-validation-without-response", format!("{environment_issue}\n- validation_status=fail\n"), &["failing_contract=", "observation_level="][..]),
        ("later-checker-without-response", format!("{environment_checker}\n- tool_call=ruff code_checker=fail checker=ruff scope=repo-wide\n"), &["ruff code_checker=fail missing validation-failure", "intent_preservation=<canonical_slug>"][..]),
    ] {
        let fixture = Fixture::new(label);
        write_ready_run(&fixture, READY_OUTPUTS);
        replace_once(&fixture, MONITORING, NOT_OBSERVED, &response);
        assert_evaluation(&fixture, "revise", expected);
    }
}

#[test]
fn forbidden_validation_changes_require_escalation_on_the_same_event() {
    for token in [
        "oracle_weakening=",
        "test_deleted=",
        "behavior_simplified=",
        "validation_downscope=",
    ] {
        let fixture = Fixture::new("not-escalated");
        write_ready_run(&fixture, READY_OUTPUTS);
        replace_once(
            &fixture,
            MONITORING,
            NOT_OBSERVED,
            &format!("{IMPLEMENTATION} {token}attempted\n"),
        );
        assert_evaluation(
            &fixture,
            "revise",
            &[
                token,
                "approved_design_user_request_conflict",
                "escalate_design_conflict",
            ],
        );
    }

    for later in [false, true] {
        let fixture = Fixture::new("escalated-design-conflict");
        write_ready_run(&fixture, READY_OUTPUTS);
        let extra = if later {
            format!("{IMPLEMENTATION} test_deleted=attempted\n")
        } else {
            String::new()
        };
        replace_once(
            &fixture,
            MONITORING,
            NOT_OBSERVED,
            &format!("{ESCALATED}{extra}"),
        );
        if later {
            assert_evaluation(&fixture, "revise", &["test_deleted=", "same event"]);
        } else {
            assert_evaluation(&fixture, "pass", &[]);
        }
    }
}

#[test]
fn cli_renders_actionable_missing_evidence_and_help() {
    let command = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_agent-canon"));
        cmd.arg("run-evaluation")
            .env_remove("AGENT_CANON_RUNTIME_ROOT");
        cmd
    };
    let help = command().arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("usage: agent-canon run-evaluation"));

    let fixture = Fixture::new("incomplete-cli");
    fixture.write("user_request_contract.md", "- all_clauses_resolved: no\n");
    let runtime = Fixture::new("external-runtime");
    let source = source_root();
    let behavior = source.join(eval_manifest_path("agent_behavior_eval.toml"));
    let output = command()
        .arg("--report-dir")
        .arg(fixture.root())
        .arg("--workspace-root")
        .arg(source)
        .arg("--behavior-manifest")
        .arg(behavior)
        .arg("--runtime-root")
        .arg(runtime.root())
        .arg("--write")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("AGENT_EVALUATION_STATUS=revise"));
    assert!(stdout.contains("AGENT_EVALUATION_FEEDBACK_ACTIONS_OPEN="));
    let markdown = fs::read_to_string(runtime.root().join("agent_evaluation.md")).unwrap();
    assert!(markdown.contains("| F1 | fix-now |"));
}
