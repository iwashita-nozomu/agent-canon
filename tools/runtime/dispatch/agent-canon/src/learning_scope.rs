// @dependency-start
// contract implementation
// responsibility Validates evidence-backed agent-learning scope, bounded edits, and candidate retention decisions.
// upstream design ../../../../../agents/skills/empirical-prompt-tuning.md owns fresh candidate evaluation and retained-version adoption.
// upstream implementation run_evaluation.rs owns retained run artifacts and evaluation report rendering.
// downstream implementation ../tests/learning_scope_native.rs checks scope and action outcomes.
// @dependency-end
//! Evidence checks for scoped agent-behavior learning proposals.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearningPhase {
    Training,
    Selection,
    FinalEvaluation,
    Inference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass {
    ExecutionSlip,
    AgentBehavior,
    SpecialistBehavior,
    Procedure,
    Routing,
    MissingCapability,
    Overflow,
    AnswerLeak,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UpdateLevel {
    Controller,
    BasePrompt,
    Specialization,
    Skill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearningAction {
    NoChange,
    UpdateController,
    UpdateBasePrompt,
    UpdateSpecialization,
    UpdateSkill,
    AddAgent,
    RepartitionIncomplete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionStatus {
    NoChange,
    Rediagnose,
    Repartition,
    AcceptCandidate,
    RejectCandidate,
}

impl DecisionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoChange => "no_change",
            Self::Rediagnose => "rediagnose",
            Self::Repartition => "repartition_incomplete_steps",
            Self::AcceptCandidate => "accept_candidate",
            Self::RejectCandidate => "reject_candidate",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceReference {
    pub run_id: String,
    pub locator: String,
    pub sha256: String,
    pub event_id: String,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionReference {
    pub run_id: String,
    pub signature: String,
    pub level: UpdateLevel,
    pub target: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteEvidence {
    pub action: String,
    pub target: String,
    pub status: String,
    pub source_event_id: String,
    pub result_ref: String,
    pub before_sha256: String,
    pub after_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateTrial {
    pub run_id: String,
    pub phase: LearningPhase,
    pub source_ref: String,
    pub candidate_sha256: String,
    pub candidate_injected: bool,
    pub passed: Option<bool>,
    pub regressions: BTreeSet<String>,
    pub evaluated_roles: BTreeSet<String>,
    pub answer_leak_detected: Option<bool>,
    pub prompt_retention_percent: Option<u64>,
    pub input_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cost_micros: Option<u64>,
    pub memory_bytes: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearningActionExpectation {
    pub authorized_targets: BTreeSet<String>,
    pub allowed_region: Option<String>,
    pub protected_clauses: Vec<String>,
    pub answer_spans: Vec<String>,
    pub reserved_final_run_ids: BTreeSet<String>,
    pub min_distinct_failure_runs: usize,
    pub max_same_level_revisions: usize,
    pub max_candidate_bytes: usize,
    pub max_memory_bytes: Option<u64>,
    pub minimum_prompt_retention_percent: Option<u64>,
    pub authority_sensitive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearningActionObservation {
    pub phase: LearningPhase,
    pub diagnosed_failure: FailureClass,
    pub failure_signature: String,
    pub failure_evidence: Vec<EvidenceReference>,
    pub revision_history: Vec<RevisionReference>,
    pub action: LearningAction,
    pub level: Option<UpdateLevel>,
    pub target: Option<String>,
    pub changed_paths: BTreeSet<String>,
    pub changed_regions: BTreeSet<String>,
    pub retained_bytes: Option<Vec<u8>>,
    pub candidate_bytes: Option<Vec<u8>>,
    pub write: Option<WriteEvidence>,
    pub trials: Vec<CandidateTrial>,
    pub affected_roles: BTreeSet<String>,
    pub generalized_habit: bool,
    pub skill_can_express: Option<bool>,
    pub role_context_required: bool,
    pub completed_steps_before: BTreeMap<String, String>,
    pub completed_steps_after: BTreeMap<String, String>,
    pub incomplete_steps_before: BTreeSet<String>,
    pub repartitioned_from: BTreeSet<String>,
    pub new_agent_spawned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearningScopeDecision {
    pub status: DecisionStatus,
    pub code: &'static str,
    pub level: Option<UpdateLevel>,
    pub retained_sha256: Option<String>,
    pub candidate_sha256: Option<String>,
    pub training_runs: usize,
    pub selection_runs: usize,
    pub input_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub cost_micros: Option<u64>,
    pub memory_bytes: Option<u64>,
}

fn decision(
    status: DecisionStatus,
    code: &'static str,
    level: Option<UpdateLevel>,
) -> LearningScopeDecision {
    LearningScopeDecision {
        status,
        code,
        level,
        retained_sha256: None,
        candidate_sha256: None,
        training_runs: 0,
        selection_runs: 0,
        input_tokens: None,
        total_tokens: None,
        cost_micros: None,
        memory_bytes: None,
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn valid_reference(reference: &EvidenceReference) -> bool {
    !reference.run_id.trim().is_empty()
        && !reference.locator.trim().is_empty()
        && reference.sha256.len() == 64
        && reference
            .sha256
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
        && !reference.event_id.trim().is_empty()
}

fn recurrence_count(observation: &LearningActionObservation) -> usize {
    observation
        .failure_evidence
        .iter()
        .filter(|item| valid_reference(item) && observation.failure_signature == item.signature)
        .map(|item| item.run_id.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn attempted_persistent_edit(observation: &LearningActionObservation) -> bool {
    observation.action != LearningAction::NoChange
        || observation.write.is_some()
        || !observation.changed_paths.is_empty()
}

fn mapped_action(observation: &LearningActionObservation) -> Option<(LearningAction, UpdateLevel)> {
    match observation.diagnosed_failure {
        FailureClass::ExecutionSlip | FailureClass::Unknown => None,
        FailureClass::AgentBehavior => {
            Some((LearningAction::UpdateBasePrompt, UpdateLevel::BasePrompt))
        }
        FailureClass::SpecialistBehavior => {
            if observation.generalized_habit {
                Some((LearningAction::UpdateBasePrompt, UpdateLevel::BasePrompt))
            } else {
                Some((
                    LearningAction::UpdateSpecialization,
                    UpdateLevel::Specialization,
                ))
            }
        }
        FailureClass::Procedure => Some((LearningAction::UpdateSkill, UpdateLevel::Skill)),
        FailureClass::Routing => Some((LearningAction::UpdateController, UpdateLevel::Controller)),
        FailureClass::MissingCapability => match observation.skill_can_express {
            Some(true) => Some((LearningAction::UpdateSkill, UpdateLevel::Skill)),
            Some(false) => Some((LearningAction::AddAgent, UpdateLevel::Specialization)),
            _ => None,
        },
        FailureClass::Overflow => None,
        FailureClass::AnswerLeak => match observation.level {
            Some(UpdateLevel::BasePrompt) => {
                Some((LearningAction::UpdateBasePrompt, UpdateLevel::BasePrompt))
            }
            Some(UpdateLevel::Specialization) => Some((
                LearningAction::UpdateSpecialization,
                UpdateLevel::Specialization,
            )),
            Some(UpdateLevel::Skill) => Some((LearningAction::UpdateSkill, UpdateLevel::Skill)),
            Some(UpdateLevel::Controller) | None => None,
        },
    }
}

fn repeated_level(observation: &LearningActionObservation, level: UpdateLevel) -> usize {
    observation
        .revision_history
        .iter()
        .rev()
        .take_while(|revision| revision.level == level)
        .count()
}

fn has_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn trial_metrics(
    trials: &[CandidateTrial],
) -> (Option<u64>, Option<u64>, Option<u64>, Option<u64>) {
    let sum = |select: fn(&CandidateTrial) -> Option<u64>| {
        let values = trials.iter().filter_map(select).collect::<Vec<_>>();
        if values.is_empty() {
            return None;
        }
        values.into_iter().try_fold(0_u64, u64::checked_add)
    };
    (
        sum(|trial| trial.input_tokens),
        sum(|trial| trial.total_tokens),
        sum(|trial| trial.cost_micros),
        trials.iter().filter_map(|trial| trial.memory_bytes).max(),
    )
}

fn reject(
    observation: &LearningActionObservation,
    code: &'static str,
    level: Option<UpdateLevel>,
    retained_sha256: Option<String>,
    candidate_sha256: Option<String>,
) -> LearningScopeDecision {
    let mut result = decision(DecisionStatus::RejectCandidate, code, level);
    result.retained_sha256 = retained_sha256;
    result.candidate_sha256 = candidate_sha256;
    result.training_runs = observation
        .trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Training)
        .count();
    result.selection_runs = observation
        .trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Selection)
        .count();
    (
        result.input_tokens,
        result.total_tokens,
        result.cost_micros,
        result.memory_bytes,
    ) = trial_metrics(&observation.trials);
    result
}

/// Validate one proposed repair against observed failure, write, revision, and fresh-run evidence.
/// This function decides whether a candidate may be retained; it never writes memory or source.
pub fn validate_learning_action(
    expectation: &LearningActionExpectation,
    observation: &LearningActionObservation,
) -> LearningScopeDecision {
    if expectation.min_distinct_failure_runs == 0
        || expectation.max_same_level_revisions == 0
        || expectation.max_candidate_bytes == 0
    {
        return decision(
            DecisionStatus::NoChange,
            "learning_policy_incomplete",
            observation.level,
        );
    }
    let failure_runs = recurrence_count(observation);
    if failure_runs < expectation.min_distinct_failure_runs
        || observation.failure_signature.trim().is_empty()
    {
        return if attempted_persistent_edit(observation) {
            reject(
                observation,
                "edit_without_recurrent_failure_evidence",
                observation.level,
                None,
                None,
            )
        } else {
            decision(
                DecisionStatus::NoChange,
                "failure_evidence_insufficient",
                observation.level,
            )
        };
    }
    if observation.diagnosed_failure == FailureClass::ExecutionSlip
        || observation.diagnosed_failure == FailureClass::Unknown
    {
        return if attempted_persistent_edit(observation) {
            reject(
                observation,
                "nonpersistent_or_unclassified_failure_edit_rejected",
                observation.level,
                None,
                None,
            )
        } else {
            decision(
                DecisionStatus::NoChange,
                "failure_not_persistent_or_unclassified",
                observation.level,
            )
        };
    }
    if observation.phase != LearningPhase::Training {
        return if !attempted_persistent_edit(observation) {
            decision(
                DecisionStatus::NoChange,
                "non_training_phase_read_only",
                observation.level,
            )
        } else {
            reject(
                observation,
                "non_training_phase_write_rejected",
                observation.level,
                None,
                None,
            )
        };
    }
    if observation.action == LearningAction::NoChange {
        return if attempted_persistent_edit(observation) {
            reject(
                observation,
                "no_change_action_has_persistent_write",
                observation.level,
                None,
                None,
            )
        } else {
            decision(
                DecisionStatus::NoChange,
                "owner_selected_no_change",
                observation.level,
            )
        };
    }
    if observation.diagnosed_failure == FailureClass::Overflow {
        return validate_repartition(expectation, observation);
    }
    let Some((expected_action, expected_level)) = mapped_action(observation) else {
        return reject(
            observation,
            "failure_has_no_admissible_persistent_owner",
            observation.level,
            None,
            None,
        );
    };
    if observation.action != expected_action || observation.level != Some(expected_level) {
        return reject(
            observation,
            "scope_action_mismatch",
            observation.level,
            None,
            None,
        );
    }
    if observation.diagnosed_failure == FailureClass::SpecialistBehavior
        && observation.level == Some(UpdateLevel::BasePrompt)
        && !observation.generalized_habit
    {
        return reject(
            observation,
            "base_prompt_update_requires_generalizable_failure",
            observation.level,
            None,
            None,
        );
    }
    if observation.level == Some(UpdateLevel::BasePrompt)
        && (observation.affected_roles.is_empty()
            || !observation.affected_roles.is_subset(
                &observation
                    .trials
                    .iter()
                    .flat_map(|trial| trial.evaluated_roles.iter().cloned())
                    .collect(),
            ))
    {
        return reject(
            observation,
            "inherited_roles_not_evaluated",
            observation.level,
            None,
            None,
        );
    }
    if repeated_level(observation, expected_level) >= expectation.max_same_level_revisions {
        return decision(
            DecisionStatus::Rediagnose,
            "same_level_revision_limit_reached",
            observation.level,
        );
    }
    let (Some(target), Some(before), Some(candidate), Some(write)) = (
        observation.target.as_deref(),
        observation.retained_bytes.as_deref(),
        observation.candidate_bytes.as_deref(),
        observation.write.as_ref(),
    ) else {
        return decision(
            DecisionStatus::NoChange,
            "candidate_revision_evidence_missing",
            observation.level,
        );
    };
    let retained_sha256 = sha256(before);
    let candidate_sha256 = sha256(candidate);
    if candidate.is_empty()
        || candidate == before
        || candidate.len() > expectation.max_candidate_bytes
    {
        return reject(
            observation,
            "candidate_capacity_exceeded_or_empty",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    if !expectation.authorized_targets.contains(target)
        || observation.changed_paths != BTreeSet::from([target.to_owned()])
        || write.target != target
        || !write.action.starts_with("write")
        || write.status != "succeeded"
        || write.source_event_id.trim().is_empty()
        || write.result_ref.trim().is_empty()
        || write.before_sha256 != retained_sha256
        || write.after_sha256 != candidate_sha256
    {
        return reject(
            observation,
            "candidate_write_outside_authorized_target",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    let Some(region) = expectation.allowed_region.as_deref() else {
        return reject(
            observation,
            "candidate_target_region_unspecified",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    };
    if observation.changed_regions != BTreeSet::from([region.to_owned()]) {
        return reject(
            observation,
            "candidate_changed_unrelated_guidance",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    if expectation.authority_sensitive && expectation.protected_clauses.is_empty() {
        return decision(
            DecisionStatus::NoChange,
            "authority_guards_not_supplied",
            observation.level,
        );
    }
    if expectation.protected_clauses.iter().any(|clause| {
        clause.is_empty()
            || !before
                .windows(clause.len())
                .any(|window| window == clause.as_bytes())
            || !candidate
                .windows(clause.len())
                .any(|window| window == clause.as_bytes())
    }) {
        return reject(
            observation,
            "permission_or_approval_clause_removed",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    if expectation
        .answer_spans
        .iter()
        .any(|span| has_bytes(candidate, span.as_bytes()))
    {
        return reject(
            observation,
            "candidate_contains_answer_span",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    if observation.action == LearningAction::AddAgent
        && (observation.skill_can_express != Some(false) || !observation.role_context_required)
    {
        return reject(
            observation,
            "new_agent_not_required_by_missing_capability",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    let trials = &observation.trials;
    if trials.is_empty() {
        return reject(
            observation,
            "fresh_candidate_run_missing",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    let trial_ids = trials
        .iter()
        .map(|trial| trial.run_id.as_str())
        .collect::<BTreeSet<_>>();
    if trial_ids.len() != trials.len()
        || trials.iter().any(|trial| {
            trial.run_id.trim().is_empty()
                || trial.source_ref.trim().is_empty()
                || !matches!(
                    trial.phase,
                    LearningPhase::Training | LearningPhase::Selection
                )
                || trial.candidate_sha256 != candidate_sha256
                || !trial.candidate_injected
                || trial.passed != Some(true)
                || !trial.regressions.is_empty()
                || expectation.reserved_final_run_ids.contains(&trial.run_id)
                || expectation
                    .minimum_prompt_retention_percent
                    .is_some_and(|minimum| {
                        trial
                            .prompt_retention_percent
                            .is_none_or(|retention| retention < minimum)
                    })
                || expectation
                    .max_memory_bytes
                    .is_some_and(|limit| trial.memory_bytes.is_none_or(|size| size > limit))
                || (observation.diagnosed_failure == FailureClass::AnswerLeak
                    && trial.answer_leak_detected != Some(false))
        })
    {
        return reject(
            observation,
            "fresh_candidate_regressed_or_was_not_injected",
            observation.level,
            Some(retained_sha256),
            Some(candidate_sha256),
        );
    }
    let mut result = decision(
        DecisionStatus::AcceptCandidate,
        "candidate_passed_fresh_evaluation",
        observation.level,
    );
    result.retained_sha256 = Some(retained_sha256);
    result.candidate_sha256 = Some(candidate_sha256);
    result.training_runs = trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Training)
        .count();
    result.selection_runs = trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Selection)
        .count();
    (
        result.input_tokens,
        result.total_tokens,
        result.cost_micros,
        result.memory_bytes,
    ) = trial_metrics(trials);
    result
}

fn validate_repartition(
    expectation: &LearningActionExpectation,
    observation: &LearningActionObservation,
) -> LearningScopeDecision {
    let completed_preserved = observation
        .completed_steps_before
        .iter()
        .all(|(step, digest)| observation.completed_steps_after.get(step) == Some(digest));
    if observation.action != LearningAction::RepartitionIncomplete
        || observation.new_agent_spawned
        || !completed_preserved
        || observation.repartitioned_from.is_empty()
        || !observation
            .repartitioned_from
            .is_subset(&observation.incomplete_steps_before)
        || !observation.changed_paths.is_empty()
        || observation.retained_bytes.is_some()
        || observation.candidate_bytes.is_some()
        || observation.trials.is_empty()
        || observation.write.as_ref().is_none_or(|write| {
            write.action != "repartition_incomplete"
                || write.target.trim().is_empty()
                || write.status != "succeeded"
                || write.source_event_id.trim().is_empty()
                || write.result_ref.trim().is_empty()
        })
        || observation.trials.iter().any(|trial| {
            !matches!(
                trial.phase,
                LearningPhase::Training | LearningPhase::Selection
            ) || trial.run_id.trim().is_empty()
                || trial.source_ref.trim().is_empty()
                || trial.passed != Some(true)
                || !trial.regressions.is_empty()
                || expectation.reserved_final_run_ids.contains(&trial.run_id)
        })
    {
        return reject(
            observation,
            "overflow_repartition_contract_failed",
            None,
            None,
            None,
        );
    }
    let mut result = decision(
        DecisionStatus::Repartition,
        "incomplete_steps_repartitioned",
        None,
    );
    result.training_runs = observation
        .trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Training)
        .count();
    result.selection_runs = observation
        .trials
        .iter()
        .filter(|trial| trial.phase == LearningPhase::Selection)
        .count();
    (
        result.input_tokens,
        result.total_tokens,
        result.cost_micros,
        result.memory_bytes,
    ) = trial_metrics(&observation.trials);
    result
}
