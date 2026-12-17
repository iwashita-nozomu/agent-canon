// @dependency-start
// contract implementation
// responsibility Verifies OPST curriculum isolation and the bounded CPU training route.
// upstream design ../src/opst.rs owns the public OPST APIs and checkpoint format
// upstream design ../../../../../documents/design/opst-implementation.md fixes the method-to-code boundary
// @dependency-end

use agent_canon::opst::{
    run_curriculum_round, AnswerComparator, BackendValue, CallUsage, CurriculumBackend,
    CurriculumProvenance, CurriculumReport, ExactAnswerComparator, FilterMode, GeneratedProblem,
    OpstCheckpoint, OpstTrainer, OpstTrainingConfig, RejectionReason, TrainingObjective,
};
use std::collections::BTreeSet;
use std::collections::VecDeque;

#[derive(Clone)]
struct FixtureCase {
    generated: GeneratedProblem,
    fresh: String,
    paraphrase: String,
    paraphrase_answer: String,
    rollouts: Vec<String>,
    oracle: Option<String>,
}

struct FixtureBackend {
    cases: VecDeque<FixtureCase>,
    current: Option<FixtureCase>,
    calls: Vec<String>,
}

impl FixtureBackend {
    fn new(cases: Vec<FixtureCase>) -> Self {
        Self {
            cases: cases.into(),
            current: None,
            calls: Vec::new(),
        }
    }

    fn current(&self) -> &FixtureCase {
        self.current
            .as_ref()
            .expect("generation initializes a case")
    }

    fn value<T>(value: T) -> BackendValue<T> {
        BackendValue {
            value,
            usage: CallUsage {
                calls: 1,
                input_tokens: Some(2),
                output_tokens: Some(1),
                estimated_cost_microunits: Some(3),
            },
        }
    }
}

impl CurriculumBackend for FixtureBackend {
    fn provenance(&self) -> CurriculumProvenance {
        CurriculumProvenance {
            backend_id: "fixture-backend".into(),
            model_id: "fixture-model".into(),
            model_revision: "fixture-revision-1".into(),
            prompt_template_digest: "fixture-prompts-v1".into(),
            seed: 17,
        }
    }

    fn generate(&mut self, topic: &str) -> Result<BackendValue<GeneratedProblem>, String> {
        self.calls.push(format!("generate:{topic}"));
        self.current = Some(
            self.cases
                .pop_front()
                .ok_or_else(|| "fixture has no remaining generation".to_owned())?,
        );
        Ok(Self::value(self.current().generated.clone()))
    }

    fn solve_fresh(&mut self, question: &str) -> Result<BackendValue<String>, String> {
        assert_eq!(question, self.current().generated.question);
        self.calls.push(format!("fresh:{question}"));
        Ok(Self::value(self.current().fresh.clone()))
    }

    fn paraphrase(&mut self, question: &str) -> Result<BackendValue<String>, String> {
        assert_eq!(question, self.current().generated.question);
        self.calls.push(format!("paraphrase:{question}"));
        Ok(Self::value(self.current().paraphrase.clone()))
    }

    fn solve_paraphrase(
        &mut self,
        paraphrased_question: &str,
    ) -> Result<BackendValue<String>, String> {
        assert_eq!(paraphrased_question, self.current().paraphrase);
        self.calls
            .push(format!("paraphrase-solve:{paraphrased_question}"));
        Ok(Self::value(self.current().paraphrase_answer.clone()))
    }

    fn student_rollouts(
        &mut self,
        question: &str,
        rollout_count: usize,
    ) -> Result<BackendValue<Vec<String>>, String> {
        assert_eq!(question, self.current().generated.question);
        assert_eq!(rollout_count, self.current().rollouts.len());
        self.calls.push(format!("rollouts:{question}"));
        Ok(Self::value(self.current().rollouts.clone()))
    }

    fn independent_oracle(
        &mut self,
        question: &str,
    ) -> Result<Option<BackendValue<String>>, String> {
        assert_eq!(question, self.current().generated.question);
        Ok(self.current().oracle.clone().map(Self::value))
    }
}

fn case(
    question: &str,
    rationale: &str,
    answer: &str,
    fresh: &str,
    paraphrase: &str,
    paraphrase_answer: &str,
    rollouts: &[&str],
    oracle: Option<&str>,
) -> FixtureCase {
    FixtureCase {
        generated: GeneratedProblem {
            question: question.into(),
            rationale: rationale.into(),
            answer: answer.into(),
        },
        fresh: fresh.into(),
        paraphrase: paraphrase.into(),
        paraphrase_answer: paraphrase_answer.into(),
        rollouts: rollouts.iter().map(|answer| (*answer).into()).collect(),
        oracle: oracle.map(str::to_owned),
    }
}

fn run_one(
    backend: &mut FixtureBackend,
    seen: &mut BTreeSet<String>,
    mode: FilterMode,
    rollouts: usize,
) -> CurriculumReport {
    run_curriculum_round(
        &["fixture topic".into()],
        1,
        mode,
        rollouts,
        seen,
        backend,
        &ExactAnswerComparator,
    )
    .unwrap()
}

#[test]
fn paraphrase_answer_change_is_rejected_separately() {
    let mut backend = FixtureBackend::new(vec![case(
        "Which color has more dots?",
        "Count the red dots.",
        "red",
        "red",
        "Compare the dot colors.",
        "blue",
        &["red", "blue"],
        None,
    )]);
    let mut seen = BTreeSet::new();

    let report = run_one(
        &mut backend,
        &mut seen,
        FilterMode::PseudoVerificationAndDifficulty,
        2,
    );

    assert_eq!(report.rows.len(), 1);
    assert_eq!(
        report.rows[0].rejection,
        Some(RejectionReason::ParaphraseAnswerMismatch)
    );
    assert_eq!(report.counts.pseudo_verification_rejected, 1);
    assert_eq!(report.counts.too_easy, 0);
    assert!(!backend
        .calls
        .iter()
        .any(|call| call.starts_with("rollouts:")));
}

#[test]
fn unstable_candidate_and_oracle_disagreement_are_reported_without_leaking_answers() {
    let mut backend = FixtureBackend::new(vec![case(
        "Which color has more dots?",
        "The candidate rationale says red.",
        "red",
        "red",
        "Compare the number of dots by color.",
        "red",
        &["red", "blue"],
        Some("blue"),
    )]);
    let mut seen = BTreeSet::new();

    let report = run_one(
        &mut backend,
        &mut seen,
        FilterMode::PseudoVerificationAndDifficulty,
        2,
    );

    assert!(report.rows[0].accepted);
    assert_eq!(
        report.rows[0].consensus,
        Some(agent_canon::opst::Consensus {
            matching_rollouts: 1,
            total_rollouts: 2,
        })
    );
    assert_eq!(report.rows[0].oracle_matches_candidate, Some(false));
    assert_eq!(report.counts.oracle_disagreements, 1);
    assert_eq!(report.counts.accepted, 1);
    assert_eq!(report.counts.usage.calls, 6);
    assert_eq!(report.counts.usage.estimated_cost_microunits, Some(18));

    let scenario_json = serde_json::to_string(&report.skill_evaluation_scenarios).unwrap();
    assert!(scenario_json.contains("Which color has more dots?"));
    assert!(!scenario_json.contains("candidate rationale"));
    assert!(!scenario_json.contains("red"));
    assert!(!scenario_json.contains("blue"));
}

#[test]
fn self_consistent_wrong_candidate_is_not_called_correct() {
    let mut backend = FixtureBackend::new(vec![case(
        "Which color has more dots?",
        "The generated candidate claims red.",
        "red",
        "red",
        "Compare the number of dots by color.",
        "red",
        &["red", "red"],
        Some("blue"),
    )]);
    let mut seen = BTreeSet::new();

    let report = run_one(
        &mut backend,
        &mut seen,
        FilterMode::PseudoVerificationAndDifficulty,
        2,
    );

    assert_eq!(
        report.rows[0].consensus,
        Some(agent_canon::opst::Consensus {
            matching_rollouts: 2,
            total_rollouts: 2,
        })
    );
    assert_eq!(report.rows[0].oracle_matches_candidate, Some(false));
    assert_eq!(report.counts.oracle_disagreements, 1);
    assert_eq!(report.counts.too_easy, 1);
    assert_eq!(report.counts.accepted, 0);
}

#[test]
fn exact_problem_text_is_deduplicated_across_topics_and_rounds() {
    let repeated = case(
        "How many dots are red?",
        "Count the red dots.",
        "three",
        "three",
        "Count red dots.",
        "three",
        &[],
        None,
    );
    let mut backend = FixtureBackend::new(vec![repeated.clone(), repeated]);
    let mut seen = BTreeSet::new();

    let first = run_one(&mut backend, &mut seen, FilterMode::NoFilter, 0);
    let second = run_curriculum_round(
        &["different topic".into()],
        1,
        FilterMode::NoFilter,
        0,
        &mut seen,
        &mut backend,
        &ExactAnswerComparator,
    )
    .unwrap();

    assert!(first.rows[0].accepted);
    assert_eq!(
        second.rows[0].rejection,
        Some(RejectionReason::DuplicateWithinOrAcrossRounds)
    );
    assert_eq!(second.counts.duplicate, 1);
    assert_eq!(backend.calls.len(), 2);
}

fn curriculum_problem(id: &str, question: &str, answer: &str) -> CurriculumReport {
    let row = agent_canon::opst::CurriculumRow {
        id: id.into(),
        topic: "fixture".into(),
        question: question.into(),
        rationale: "because".into(),
        candidate_answer: answer.into(),
        fresh_context_answer: Some(answer.into()),
        paraphrased_question: Some(question.into()),
        paraphrase_answer: Some(answer.into()),
        student_rollout_answers: vec![answer.into(), "other".into()],
        oracle_answer: None,
        oracle_matches_candidate: None,
        consensus: Some(agent_canon::opst::Consensus {
            matching_rollouts: 1,
            total_rollouts: 2,
        }),
        accepted: true,
        rejection: None,
    };
    CurriculumReport {
        schema_version: 1,
        filter_mode: FilterMode::PseudoVerificationAndDifficulty,
        provenance: CurriculumProvenance {
            backend_id: "fixture-backend".into(),
            model_id: "fixture-model".into(),
            model_revision: "fixture-revision-1".into(),
            prompt_template_digest: "fixture-prompts-v1".into(),
            seed: 17,
        },
        skill_evaluation_scenarios: vec![agent_canon::opst::SkillEvaluationScenario {
            scenario_id: id.into(),
            task: question.into(),
        }],
        rows: vec![row],
        counts: agent_canon::opst::CurriculumCounts {
            accepted: 1,
            ..Default::default()
        },
    }
}

fn fixture_vocabulary() -> Vec<String> {
    [
        "<|eos|>", "why", "blue", "red", "because", "yes", "no", "other",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

#[test]
fn cpu_training_changes_student_weights_and_returns_ema_teacher() {
    let curriculum = curriculum_problem("p1", "why blue", "yes");
    let config = OpstTrainingConfig {
        ema_rate: 0.25,
        max_new_tokens: 3,
        ..OpstTrainingConfig::cpu_fixture()
    };
    let mut trainer = OpstTrainer::new(
        fixture_vocabulary(),
        11,
        "fixture-lineage".into(),
        config.clone(),
    )
    .unwrap();
    let initial_student = trainer.student.clone();
    let initial_teacher = trainer.teacher.clone();
    let student_logits = initial_student
        .student_next_token_logits("why blue", "")
        .unwrap();
    let teacher_logits = initial_student
        .teacher_next_token_logits("why blue", "because red yes", "")
        .unwrap();
    assert!(student_logits
        .iter()
        .zip(&teacher_logits)
        .any(|(student, teacher)| (student - teacher).abs() > 1e-12));

    let report = trainer
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &curriculum, 1)
        .unwrap();

    assert!(trainer
        .student
        .weights
        .iter()
        .zip(&initial_student.weights)
        .any(|(after, before)| after != before));
    assert_eq!(report.objective, TrainingObjective::OpstSkewJs);
    assert_eq!(report.evaluation_target, "ema_teacher");
    for ((teacher, old_teacher), student) in trainer
        .teacher
        .weights
        .iter()
        .zip(&initial_teacher.weights)
        .zip(&trainer.student.weights)
    {
        let expected = 0.75 * old_teacher + 0.25 * student;
        assert!((teacher - expected).abs() < 1e-12);
    }
}

#[test]
fn checkpoint_resume_preserves_optimizer_random_and_round_state() {
    let first = curriculum_problem("p1", "why blue", "yes");
    let second = curriculum_problem("p2", "why red", "no");
    let config = OpstTrainingConfig {
        max_new_tokens: 3,
        ..OpstTrainingConfig::cpu_fixture()
    };
    let vocabulary = fixture_vocabulary();
    let mut uninterrupted = OpstTrainer::new(
        vocabulary.clone(),
        23,
        "fixture-lineage".into(),
        config.clone(),
    )
    .unwrap();
    let mut interrupted =
        OpstTrainer::new(vocabulary, 23, "fixture-lineage".into(), config.clone()).unwrap();

    uninterrupted
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &first, 1)
        .unwrap();
    interrupted
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &first, 1)
        .unwrap();
    assert!(
        uninterrupted.checkpoint() == interrupted.checkpoint(),
        "fresh trainers diverged after the same first round"
    );
    let pre_resume = interrupted.checkpoint();
    let serialized = pre_resume.to_json_bytes().unwrap();
    let checkpoint = OpstCheckpoint::from_json_bytes(&serialized).unwrap();
    assert!(
        checkpoint == pre_resume,
        "JSON checkpoint round-trip changed state"
    );
    let mut resumed = OpstTrainer::resume(checkpoint, "fixture-lineage", &config).unwrap();

    uninterrupted
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &second, 1)
        .unwrap();
    resumed
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &second, 1)
        .unwrap();

    let expected = uninterrupted.checkpoint();
    let actual = resumed.checkpoint();
    assert!(
        expected.student == actual.student,
        "student state differs after resume"
    );
    assert!(
        expected.teacher == actual.teacher,
        "teacher state differs after resume"
    );
    assert!(
        expected.optimizer == actual.optimizer,
        "optimizer state differs after resume"
    );
    assert_eq!(
        expected.random_state, actual.random_state,
        "random state differs after resume"
    );
    assert_eq!(expected.seen_problem_ids, actual.seen_problem_ids);
    assert_eq!(
        expected.curriculum_round_digests,
        actual.curriculum_round_digests
    );
    assert_eq!(resumed.completed_rounds, 2);
    assert_eq!(resumed.completed_steps, 2);
}

#[test]
fn cpu_fixture_masks_generated_padding_after_eos() {
    let curriculum = curriculum_problem("p1", "why blue", "yes");
    let config = OpstTrainingConfig {
        max_new_tokens: 4,
        ..OpstTrainingConfig::cpu_fixture()
    };
    let mut trainer =
        OpstTrainer::new(fixture_vocabulary(), 31, "fixture-lineage".into(), config).unwrap();
    trainer.student.bias.fill(-1000.0);
    trainer.student.bias[trainer.student.eos_token_id] = 1000.0;
    trainer.teacher = trainer.student.clone();

    let report = trainer
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &curriculum, 1)
        .unwrap();

    assert_eq!(report.unmasked_tokens, 1);
}

#[test]
fn sft_generated_answer_is_a_separate_training_objective() {
    let curriculum = curriculum_problem("p1", "why blue", "yes");
    let mut trainer = OpstTrainer::new(
        fixture_vocabulary(),
        41,
        "fixture-lineage".into(),
        OpstTrainingConfig::cpu_fixture(),
    )
    .unwrap();

    let report = trainer
        .train_curriculum_round(TrainingObjective::SftGeneratedAnswer, &curriculum, 1)
        .unwrap();

    assert_eq!(report.objective, TrainingObjective::SftGeneratedAnswer);
    assert_eq!(report.unmasked_tokens, 2);
    assert!(trainer.completed_steps == 1);
}

#[test]
fn resume_rejects_a_different_curriculum_identity() {
    let curriculum = curriculum_problem("p1", "why blue", "yes");
    let config = OpstTrainingConfig::cpu_fixture();
    let mut trainer = OpstTrainer::new(
        fixture_vocabulary(),
        51,
        "fixture-lineage".into(),
        config.clone(),
    )
    .unwrap();
    trainer
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &curriculum, 1)
        .unwrap();

    let result = OpstTrainer::resume(trainer.checkpoint(), "other-lineage", &config);

    assert!(result
        .unwrap_err()
        .contains("curriculum digest does not match"));
}

#[test]
fn task_comparator_is_called_without_string_normalization() {
    assert!(ExactAnswerComparator.equivalent("answer", "answer"));
    assert!(!ExactAnswerComparator.equivalent("answer", " Answer "));
}
