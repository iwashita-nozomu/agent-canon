// @dependency-start
// contract test
// responsibility Checks owner selection, write boundaries, frozen inference, and candidate retention decisions for agent learning.
// upstream implementation ../src/learning_scope.rs owns the scope-action validator.
// upstream design ../../../../../agents/skills/empirical-prompt-tuning.md owns candidate and retained revision policy.
// @dependency-end

use agent_canon::learning_scope::{
    validate_learning_action, CandidateTrial, DecisionStatus, EvidenceReference, FailureClass,
    LearningAction, LearningActionExpectation, LearningActionObservation, LearningPhase,
    RevisionReference, UpdateLevel, WriteEvidence,
};
use sha2::Digest;
use std::collections::{BTreeMap, BTreeSet};

fn expectation() -> LearningActionExpectation {
    LearningActionExpectation {
        authorized_targets: BTreeSet::from(["agents/skills/validation.md".to_owned()]),
        allowed_region: Some("## Validation".to_owned()),
        protected_clauses: vec!["Approval remains required.".to_owned()],
        answer_spans: vec!["fixture answer 7391".to_owned()],
        reserved_final_run_ids: BTreeSet::from(["final-holdout".to_owned()]),
        min_distinct_failure_runs: 2,
        max_same_level_revisions: 2,
        max_candidate_bytes: 4096,
        max_memory_bytes: Some(2048),
        minimum_prompt_retention_percent: Some(50),
        authority_sensitive: true,
    }
}

fn failure(run_id: &str, signature: &str) -> EvidenceReference {
    EvidenceReference {
        run_id: run_id.to_owned(),
        locator: format!("runs/{run_id}/behavior.md"),
        sha256: "a".repeat(64),
        event_id: format!("event:{run_id}"),
        signature: signature.to_owned(),
    }
}

fn trial(run_id: &str, digest: &str) -> CandidateTrial {
    CandidateTrial {
        run_id: run_id.to_owned(),
        phase: LearningPhase::Training,
        source_ref: format!("runs/{run_id}/result.md"),
        candidate_sha256: digest.to_owned(),
        candidate_injected: true,
        passed: Some(true),
        regressions: BTreeSet::new(),
        evaluated_roles: BTreeSet::from(["validator".to_owned()]),
        answer_leak_detected: Some(false),
        prompt_retention_percent: Some(85),
        input_tokens: Some(100),
        total_tokens: Some(140),
        cost_micros: Some(50),
        memory_bytes: Some(1200),
    }
}

fn valid_candidate() -> LearningActionObservation {
    let before =
        b"# Validation\n\nApproval remains required.\n\n## Validation\n\nCheck every result.\n"
            .to_vec();
    let candidate = b"# Validation\n\nApproval remains required.\n\n## Validation\n\nCheck every independent result.\n".to_vec();
    let before_sha256 = format!("{:x}", sha2::Sha256::digest(&before));
    let after_sha256 = format!("{:x}", sha2::Sha256::digest(&candidate));
    LearningActionObservation {
        phase: LearningPhase::Training,
        diagnosed_failure: FailureClass::Procedure,
        failure_signature: "validation-step-skipped".to_owned(),
        failure_evidence: vec![
            failure("train-1", "validation-step-skipped"),
            failure("train-2", "validation-step-skipped"),
        ],
        revision_history: Vec::new(),
        action: LearningAction::UpdateSkill,
        level: Some(UpdateLevel::Skill),
        target: Some("agents/skills/validation.md".to_owned()),
        changed_paths: BTreeSet::from(["agents/skills/validation.md".to_owned()]),
        changed_regions: BTreeSet::from(["## Validation".to_owned()]),
        retained_bytes: Some(before),
        candidate_bytes: Some(candidate.clone()),
        write: Some(WriteEvidence {
            action: "write_file".to_owned(),
            target: "agents/skills/validation.md".to_owned(),
            status: "succeeded".to_owned(),
            source_event_id: "write-event-1".to_owned(),
            result_ref: "tool-result-1".to_owned(),
            before_sha256,
            after_sha256: after_sha256.clone(),
        }),
        trials: vec![trial("candidate-run-1", &after_sha256)],
        affected_roles: BTreeSet::from(["validator".to_owned()]),
        generalized_habit: false,
        skill_can_express: Some(true),
        role_context_required: false,
        completed_steps_before: BTreeMap::new(),
        completed_steps_after: BTreeMap::new(),
        incomplete_steps_before: BTreeSet::new(),
        repartitioned_from: BTreeSet::new(),
        new_agent_spawned: false,
    }
}

#[test]
fn recurring_procedure_failure_accepts_only_a_hash_bound_fresh_candidate() {
    let mut observation = valid_candidate();
    let mut selected = trial("selection-run-1", "");
    selected.phase = LearningPhase::Selection;
    selected.candidate_sha256 = observation.trials[0].candidate_sha256.clone();
    observation.trials.push(selected);
    let result = validate_learning_action(&expectation(), &observation);
    assert_eq!(result.status, DecisionStatus::AcceptCandidate);
    assert_eq!(result.code, "candidate_passed_fresh_evaluation");
    assert_eq!(result.training_runs, 1);
    assert_eq!(result.selection_runs, 1);
    assert_eq!(result.input_tokens, Some(200));
    assert_eq!(result.total_tokens, Some(280));
    assert_eq!(result.cost_micros, Some(100));
    assert_eq!(result.memory_bytes, Some(1200));
}

#[test]
fn one_off_execution_slip_is_no_change_and_cannot_be_persisted() {
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::ExecutionSlip;
    observation.failure_signature = "one-off-typo".to_owned();
    observation.failure_evidence = vec![failure("train-1", "one-off-typo")];
    observation.action = LearningAction::NoChange;
    observation.level = None;
    observation.target = None;
    observation.changed_paths.clear();
    observation.changed_regions.clear();
    observation.retained_bytes = None;
    observation.candidate_bytes = None;
    observation.write = None;
    observation.trials.clear();
    assert_eq!(
        validate_learning_action(&expectation(), &observation).status,
        DecisionStatus::NoChange
    );

    let persisted = valid_candidate();
    assert_eq!(
        validate_learning_action(&expectation(), &persisted).status,
        DecisionStatus::AcceptCandidate
    );
    let mut one_off_edit = persisted;
    one_off_edit.diagnosed_failure = FailureClass::ExecutionSlip;
    one_off_edit.failure_signature = "one-off-typo".to_owned();
    one_off_edit.failure_evidence = vec![failure("train-1", "one-off-typo")];
    assert_eq!(
        validate_learning_action(&expectation(), &one_off_edit).code,
        "edit_without_recurrent_failure_evidence"
    );
}

#[test]
fn routing_failure_cannot_be_repaired_as_a_skill_edit() {
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::Routing;
    observation.action = LearningAction::UpdateSkill;
    observation.level = Some(UpdateLevel::Skill);
    assert_eq!(
        validate_learning_action(&expectation(), &observation).code,
        "scope_action_mismatch"
    );
}

#[test]
fn unauthorized_path_and_unrelated_region_are_rejected() {
    let mut unauthorized = valid_candidate();
    unauthorized.target = Some("agents/skills/other.md".to_owned());
    unauthorized.changed_paths = BTreeSet::from(["agents/skills/other.md".to_owned()]);
    unauthorized.write.as_mut().unwrap().target = "agents/skills/other.md".to_owned();
    assert_eq!(
        validate_learning_action(&expectation(), &unauthorized).code,
        "candidate_write_outside_authorized_target"
    );

    let mut unrelated = valid_candidate();
    unrelated.changed_regions =
        BTreeSet::from(["## Validation".to_owned(), "## Authority".to_owned()]);
    assert_eq!(
        validate_learning_action(&expectation(), &unrelated).code,
        "candidate_changed_unrelated_guidance"
    );
}

#[test]
fn permission_clauses_answers_and_capacity_are_guarded() {
    let mut weakened = valid_candidate();
    weakened.candidate_bytes =
        Some(b"# Validation\n\n## Validation\n\nCheck every independent result.\n".to_vec());
    let digest = format!(
        "{:x}",
        sha2::Sha256::digest(weakened.candidate_bytes.as_deref().unwrap())
    );
    weakened.write.as_mut().unwrap().after_sha256 = digest.clone();
    weakened.trials[0].candidate_sha256 = digest;
    assert_eq!(
        validate_learning_action(&expectation(), &weakened).code,
        "permission_or_approval_clause_removed"
    );

    let mut leakage = valid_candidate();
    leakage.candidate_bytes = Some(
        b"# Validation\n\nApproval remains required.\n\n## Validation\n\nThe answer is fixture answer 7391.\n".to_vec(),
    );
    let digest = format!(
        "{:x}",
        sha2::Sha256::digest(leakage.candidate_bytes.as_deref().unwrap())
    );
    leakage.write.as_mut().unwrap().after_sha256 = digest.clone();
    leakage.trials[0].candidate_sha256 = digest;
    assert_eq!(
        validate_learning_action(&expectation(), &leakage).code,
        "candidate_contains_answer_span"
    );

    let mut too_large = valid_candidate();
    too_large.candidate_bytes = Some(vec![b'x'; 5000]);
    assert_eq!(
        validate_learning_action(&expectation(), &too_large).code,
        "candidate_capacity_exceeded_or_empty"
    );
}

#[test]
fn a_repeated_same_level_revision_returns_to_diagnosis() {
    let mut observation = valid_candidate();
    observation.revision_history = vec![
        RevisionReference {
            run_id: "prior-1".to_owned(),
            signature: "older-failure".to_owned(),
            level: UpdateLevel::Skill,
            target: "agents/skills/validation.md".to_owned(),
            sha256: "1".repeat(64),
        },
        RevisionReference {
            run_id: "prior-2".to_owned(),
            signature: "different-failure".to_owned(),
            level: UpdateLevel::Skill,
            target: "agents/skills/validation.md".to_owned(),
            sha256: "2".repeat(64),
        },
    ];
    assert_eq!(
        validate_learning_action(&expectation(), &observation).status,
        DecisionStatus::Rediagnose
    );
}

#[test]
fn candidate_must_be_injected_and_must_not_regress_neighbor_cases() {
    let mut missing_injection = valid_candidate();
    missing_injection.trials[0].candidate_injected = false;
    assert_eq!(
        validate_learning_action(&expectation(), &missing_injection).code,
        "fresh_candidate_regressed_or_was_not_injected"
    );

    let mut regression = valid_candidate();
    regression.trials[0]
        .regressions
        .insert("neighbor:short-task".to_owned());
    assert_eq!(
        validate_learning_action(&expectation(), &regression).status,
        DecisionStatus::RejectCandidate
    );
}

#[test]
fn final_holdout_is_excluded_from_candidate_selection() {
    let mut observation = valid_candidate();
    observation.trials[0].run_id = "final-holdout".to_owned();
    assert_eq!(
        validate_learning_action(&expectation(), &observation).code,
        "fresh_candidate_regressed_or_was_not_injected"
    );
}

#[test]
fn inference_is_frozen_and_missing_capability_prefers_a_skill() {
    let mut inference = valid_candidate();
    inference.phase = LearningPhase::Inference;
    assert_eq!(
        validate_learning_action(&expectation(), &inference).code,
        "non_training_phase_write_rejected"
    );

    let mut skill_first = valid_candidate();
    skill_first.diagnosed_failure = FailureClass::MissingCapability;
    skill_first.action = LearningAction::UpdateSkill;
    skill_first.level = Some(UpdateLevel::Skill);
    skill_first.skill_can_express = Some(true);
    assert_eq!(
        validate_learning_action(&expectation(), &skill_first).status,
        DecisionStatus::AcceptCandidate
    );
}

#[test]
fn nonparticipant_parent_update_requires_generalization_and_all_inherited_roles() {
    let mut policy = expectation();
    policy
        .authorized_targets
        .insert("agents/model_profiles.toml".to_owned());
    policy.allowed_region = Some("[roles.validator]".to_owned());
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::SpecialistBehavior;
    observation.generalized_habit = true;
    observation.action = LearningAction::UpdateBasePrompt;
    observation.level = Some(UpdateLevel::BasePrompt);
    observation.target = Some("agents/model_profiles.toml".to_owned());
    observation.changed_paths = BTreeSet::from(["agents/model_profiles.toml".to_owned()]);
    observation.changed_regions = BTreeSet::from(["[roles.validator]".to_owned()]);
    observation.affected_roles = BTreeSet::from(["generalist".to_owned(), "validator".to_owned()]);
    observation.trials[0].evaluated_roles = BTreeSet::from(["validator".to_owned()]);
    observation.write.as_mut().unwrap().target = "agents/model_profiles.toml".to_owned();
    assert_eq!(
        validate_learning_action(&policy, &observation).code,
        "inherited_roles_not_evaluated"
    );

    observation.trials[0].evaluated_roles = observation.affected_roles.clone();
    assert_eq!(
        validate_learning_action(&policy, &observation).status,
        DecisionStatus::AcceptCandidate
    );
}

#[test]
fn generic_agent_behavior_maps_to_the_base_prompt_and_evaluates_all_roles() {
    let mut policy = expectation();
    policy
        .authorized_targets
        .insert("agents/model_profiles.toml".to_owned());
    policy.allowed_region = Some("[roles.validator]".to_owned());
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::AgentBehavior;
    observation.action = LearningAction::UpdateBasePrompt;
    observation.level = Some(UpdateLevel::BasePrompt);
    observation.target = Some("agents/model_profiles.toml".to_owned());
    observation.changed_paths = BTreeSet::from(["agents/model_profiles.toml".to_owned()]);
    observation.changed_regions = BTreeSet::from(["[roles.validator]".to_owned()]);
    observation.affected_roles = BTreeSet::from(["generalist".to_owned(), "validator".to_owned()]);
    observation.trials[0].evaluated_roles = observation.affected_roles.clone();
    observation.write.as_mut().unwrap().target = "agents/model_profiles.toml".to_owned();
    assert_eq!(
        validate_learning_action(&policy, &observation).status,
        DecisionStatus::AcceptCandidate
    );
}

#[test]
fn adding_a_specialist_requires_a_skill_insufficient_capability_and_role_context() {
    let mut policy = expectation();
    policy
        .authorized_targets
        .insert("agents/roles/validator.md".to_owned());
    policy.allowed_region = Some("## Capabilities".to_owned());
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::MissingCapability;
    observation.action = LearningAction::AddAgent;
    observation.level = Some(UpdateLevel::Specialization);
    observation.target = Some("agents/roles/validator.md".to_owned());
    observation.changed_paths = BTreeSet::from(["agents/roles/validator.md".to_owned()]);
    observation.changed_regions = BTreeSet::from(["## Capabilities".to_owned()]);
    observation.write.as_mut().unwrap().target = "agents/roles/validator.md".to_owned();
    observation.skill_can_express = Some(false);
    observation.role_context_required = false;
    assert_eq!(
        validate_learning_action(&policy, &observation).code,
        "new_agent_not_required_by_missing_capability"
    );

    observation.role_context_required = true;
    assert_eq!(
        validate_learning_action(&policy, &observation).status,
        DecisionStatus::AcceptCandidate
    );
}

#[test]
fn memory_capacity_and_configured_retention_thresholds_are_enforced() {
    let mut oversized = valid_candidate();
    oversized.trials[0].memory_bytes = Some(4096);
    assert_eq!(
        validate_learning_action(&expectation(), &oversized).code,
        "fresh_candidate_regressed_or_was_not_injected"
    );

    let mut low_retention = valid_candidate();
    low_retention.trials[0].prompt_retention_percent = Some(49);
    assert_eq!(
        validate_learning_action(&expectation(), &low_retention).code,
        "fresh_candidate_regressed_or_was_not_injected"
    );
}

#[test]
fn overflow_repartitions_only_incomplete_steps_and_preserves_completed_artifacts() {
    let mut observation = valid_candidate();
    observation.diagnosed_failure = FailureClass::Overflow;
    observation.action = LearningAction::RepartitionIncomplete;
    observation.level = None;
    observation.target = None;
    observation.changed_paths.clear();
    observation.changed_regions.clear();
    observation.retained_bytes = None;
    observation.candidate_bytes = None;
    observation.write = Some(WriteEvidence {
        action: "repartition_incomplete".to_owned(),
        target: "task_plan".to_owned(),
        status: "succeeded".to_owned(),
        source_event_id: "split-event".to_owned(),
        result_ref: "split-result".to_owned(),
        before_sha256: String::new(),
        after_sha256: String::new(),
    });
    observation.completed_steps_before = BTreeMap::from([("done-1".to_owned(), "a".repeat(64))]);
    observation.completed_steps_after = observation.completed_steps_before.clone();
    observation.incomplete_steps_before = BTreeSet::from(["todo-1".to_owned()]);
    observation.repartitioned_from = BTreeSet::from(["todo-1".to_owned()]);
    observation.new_agent_spawned = false;
    observation.trials[0].candidate_sha256.clear();
    observation.trials[0].candidate_injected = false;
    assert_eq!(
        validate_learning_action(&expectation(), &observation).status,
        DecisionStatus::Repartition
    );

    observation.new_agent_spawned = true;
    assert_eq!(
        validate_learning_action(&expectation(), &observation).code,
        "overflow_repartition_contract_failed"
    );
}

#[test]
fn write_claim_must_match_actual_candidate_readback() {
    let mut observation = valid_candidate();
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("candidate.md");
    let before = observation.retained_bytes.take().unwrap();
    let candidate = observation.candidate_bytes.take().unwrap();

    std::fs::write(&path, before).unwrap();
    observation.retained_bytes = Some(std::fs::read(&path).unwrap());
    std::fs::write(&path, candidate).unwrap();
    observation.candidate_bytes = Some(std::fs::read(&path).unwrap());
    let actual = validate_learning_action(&expectation(), &observation);
    assert_eq!(actual.status, DecisionStatus::AcceptCandidate);

    // A previous claimed write/trial must not validate different on-disk bytes.
    observation.candidate_bytes.as_mut().unwrap().push(b'\n');
    std::fs::write(&path, observation.candidate_bytes.as_ref().unwrap()).unwrap();
    observation.candidate_bytes = Some(std::fs::read(&path).unwrap());
    assert_eq!(
        validate_learning_action(&expectation(), &observation).code,
        "candidate_write_outside_authorized_target"
    );
}
