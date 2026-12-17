// @dependency-start
// contract implementation
// responsibility Verifies OPST curriculum isolation and the bounded CPU training route.
// upstream design ../src/opst.rs owns the public OPST APIs and checkpoint format
// upstream design ../../../../../documents/design/opst-implementation.md fixes the method-to-code boundary
// @dependency-end

use agent_canon::opst::{
    run_curriculum_round, AnswerComparator, BackendValue, CallUsage, CpuLinearCausalLm,
    CurriculumBackend, CurriculumProvenance, CurriculumReport, ExactAnswerComparator, FilterMode,
    GeneratedProblem, OpstCheckpoint, OpstTrainer, OpstTrainingConfig, RejectionReason,
    TrainingObjective, TrainingProblem,
};
use sha2::Digest;
use std::collections::BTreeSet;
use std::collections::VecDeque;

fn fixture_digest(value: &str) -> String {
    sha2::Sha256::digest(value.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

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
            prompt_template_digest: fixture_digest("fixture call contract v1"),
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

struct BoundedArithmeticFixture {
    model: CpuLinearCausalLm,
    seed: u64,
    generated: u64,
    active_question: Option<String>,
}

impl BoundedArithmeticFixture {
    fn output(value: String, input: &str) -> BackendValue<String> {
        BackendValue {
            usage: CallUsage {
                calls: 1,
                input_tokens: Some(input.split_whitespace().count() as u64),
                output_tokens: Some(value.split_whitespace().count() as u64),
                estimated_cost_microunits: None,
            },
            value,
        }
    }

    fn answer(question: &str) -> Result<String, String> {
        let words = question.split_whitespace().collect::<Vec<_>>();
        let operation = words
            .iter()
            .position(|word| matches!(*word, "plus" | "minus"))
            .ok_or_else(|| "fixture question has no arithmetic operator".to_owned())?;
        let left = words
            .get(operation.wrapping_sub(1))
            .ok_or_else(|| "fixture question has no left operand".to_owned())?
            .parse::<i64>()
            .map_err(|error| format!("invalid left operand: {error}"))?;
        let right = words
            .get(operation + 1)
            .ok_or_else(|| "fixture question has no right operand".to_owned())?
            .parse::<i64>()
            .map_err(|error| format!("invalid right operand: {error}"))?;
        let answer = if words[operation] == "plus" {
            left + right
        } else {
            left - right
        };
        Ok(answer.to_string())
    }
}

impl CurriculumBackend for BoundedArithmeticFixture {
    fn provenance(&self) -> CurriculumProvenance {
        CurriculumProvenance {
            backend_id: "bounded-arithmetic-fixture".into(),
            model_id: "cpu-linear-causal-lm".into(),
            model_revision: "test-seed-17".into(),
            prompt_template_digest: fixture_digest(
                "topic addition; question add a plus b; rationale a plus b equals answer; paraphrase calculate a plus b",
            ),
            seed: self.seed,
        }
    }

    fn generate(&mut self, topic: &str) -> Result<BackendValue<GeneratedProblem>, String> {
        if topic != "addition" {
            return Err(format!("fixture does not generate topic: {topic}"));
        }
        let index = self.generated;
        self.generated += 1;
        let left = 1 + (index % 4) as i64;
        let right = 1 + ((index * 2 + 1) % 4) as i64;
        let answer = (left + right).to_string();
        let question = format!("add {left} plus {right}");
        self.active_question = Some(question.clone());
        let rationale = format!("{left} plus {right} equals {answer}");
        Ok(BackendValue {
            usage: CallUsage {
                calls: 1,
                input_tokens: Some(1),
                output_tokens: Some(
                    question.split_whitespace().count() as u64
                        + rationale.split_whitespace().count() as u64
                        + 1,
                ),
                estimated_cost_microunits: None,
            },
            value: GeneratedProblem {
                question,
                rationale,
                answer,
            },
        })
    }

    fn solve_fresh(&mut self, question: &str) -> Result<BackendValue<String>, String> {
        Ok(Self::output(Self::answer(question)?, question))
    }

    fn paraphrase(&mut self, question: &str) -> Result<BackendValue<String>, String> {
        let words = question.split_whitespace().collect::<Vec<_>>();
        let operator = words
            .iter()
            .position(|word| matches!(*word, "plus" | "minus"))
            .ok_or_else(|| "fixture question has no arithmetic operator".to_owned())?;
        let paraphrase = format!(
            "calculate {} {} {}",
            words[operator - 1],
            words[operator],
            words[operator + 1]
        );
        Ok(Self::output(paraphrase, question))
    }

    fn solve_paraphrase(
        &mut self,
        paraphrased_question: &str,
    ) -> Result<BackendValue<String>, String> {
        Ok(Self::output(
            Self::answer(paraphrased_question)?,
            paraphrased_question,
        ))
    }

    fn student_rollouts(
        &mut self,
        question: &str,
        rollout_count: usize,
    ) -> Result<BackendValue<Vec<String>>, String> {
        assert_eq!(self.active_question.as_deref(), Some(question));
        let mut answers = Vec::with_capacity(rollout_count);
        let mut output_tokens = 0_u64;
        for index in 0..rollout_count {
            let seed = self.seed.wrapping_add(self.generated * 31 + index as u64);
            let generated = self.model.generate_text(question, 2, seed)?;
            let answer = generated
                .split_whitespace()
                .last()
                .unwrap_or_default()
                .to_owned();
            output_tokens += generated.split_whitespace().count() as u64;
            answers.push(answer);
        }
        Ok(BackendValue {
            usage: CallUsage {
                calls: rollout_count as u64,
                input_tokens: Some(
                    question.split_whitespace().count() as u64 * rollout_count as u64,
                ),
                output_tokens: Some(output_tokens),
                estimated_cost_microunits: None,
            },
            value: answers,
        })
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
            prompt_template_digest: fixture_digest("fixture call contract v1"),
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

fn arithmetic_vocabulary() -> Vec<String> {
    [
        "<|eos|>",
        "add",
        "subtract",
        "calculate",
        "plus",
        "minus",
        "equals",
        "0",
        "1",
        "2",
        "3",
        "4",
        "5",
        "6",
        "7",
        "8",
        "9",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn set_arithmetic_fixture_weights(trainer: &mut OpstTrainer) {
    let vocabulary = &trainer.student.vocabulary;
    let size = vocabulary.len();
    let width = size * 3 + 1;
    let token = |value: &str| {
        vocabulary
            .iter()
            .position(|candidate| candidate == value)
            .unwrap()
    };
    trainer.student.weights.fill(0.0);
    trainer.student.bias.fill(0.0);
    trainer.student.bias[trainer.student.eos_token_id] = -1000.0;
    trainer.student.weights[token("4") * width + token("add")] = 6.0;
    trainer.student.weights[token("0") * width + token("subtract")] = 6.0;
    for answer in ["3", "5", "6", "8"] {
        let answer_id = token(answer);
        trainer.student.weights[answer_id * width + size + answer_id] = 1.5;
    }
    trainer.teacher = trainer.student.clone();
}

fn fixture_answer_prediction(model: &CpuLinearCausalLm, problem: &TrainingProblem) -> String {
    let logits = model
        .student_next_token_logits(&problem.question, "")
        .unwrap();
    let mut best = 0;
    for index in 1..logits.len() {
        if logits[index] > logits[best] {
            best = index;
        }
    }
    model.vocabulary[best].clone()
}

fn fixture_answer_nll(model: &CpuLinearCausalLm, problem: &TrainingProblem) -> f64 {
    let logits = model
        .student_next_token_logits(&problem.question, "")
        .unwrap();
    let target = model
        .vocabulary
        .iter()
        .position(|token| token == &problem.candidate_answer)
        .expect("fixture answer must be in the model vocabulary");
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    maximum
        + logits
            .iter()
            .map(|value| (value - maximum).exp())
            .sum::<f64>()
            .ln()
        - logits[target]
}

fn fixture_comparison_rows(
    baseline: &CpuLinearCausalLm,
    opst: &CpuLinearCausalLm,
    sft: &CpuLinearCausalLm,
    cases: &[TrainingProblem],
) -> serde_json::Value {
    let rows = cases
        .iter()
        .map(|problem| {
            let baseline_answer = fixture_answer_prediction(baseline, problem);
            let opst_answer = fixture_answer_prediction(opst, problem);
            let sft_answer = fixture_answer_prediction(sft, problem);
            let baseline_nll = fixture_answer_nll(baseline, problem);
            let opst_nll = fixture_answer_nll(opst, problem);
            let sft_nll = fixture_answer_nll(sft, problem);
            let baseline_correct = baseline_answer == problem.candidate_answer;
            let opst_correct = opst_answer == problem.candidate_answer;
            let sft_correct = sft_answer == problem.candidate_answer;
            serde_json::json!({
                "id": problem.id,
                "expected": problem.candidate_answer,
                "baseline": baseline_answer,
                "opst": opst_answer,
                "sft": sft_answer,
                "baseline_nll": baseline_nll,
                "opst_nll": opst_nll,
                "sft_nll": sft_nll,
                "opst_regressed": baseline_correct && !opst_correct,
                "sft_regressed": baseline_correct && !sft_correct,
                "opst_nll_regressed": opst_nll > baseline_nll,
                "sft_nll_regressed": sft_nll > baseline_nll
            })
        })
        .collect::<Vec<_>>();
    let count = |key: &str| {
        rows.iter()
            .filter(|row| row[key].as_bool() == Some(true))
            .count()
    };
    serde_json::json!({
        "cases": rows,
        "baseline_correct": cases.len() - rows.iter().filter(|row| row["baseline"] != row["expected"]).count(),
        "opst_correct": cases.len() - rows.iter().filter(|row| row["opst"] != row["expected"]).count(),
        "sft_correct": cases.len() - rows.iter().filter(|row| row["sft"] != row["expected"]).count(),
        "opst_regression_count": count("opst_regressed"),
        "sft_regression_count": count("sft_regressed"),
        "opst_nll_regression_count": count("opst_nll_regressed"),
        "sft_nll_regression_count": count("sft_nll_regressed")
    })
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
fn generated_cpu_curriculum_compares_opst_and_sft_at_equal_budget_and_tracks_regressions() {
    let config = OpstTrainingConfig {
        max_new_tokens: 2,
        ..OpstTrainingConfig::cpu_fixture()
    };
    let vocabulary = arithmetic_vocabulary();
    let mut opst = OpstTrainer::new(
        vocabulary.clone(),
        17,
        "bounded-arithmetic-fixture-v1".into(),
        config.clone(),
    )
    .unwrap();
    let mut sft = OpstTrainer::new(
        vocabulary,
        17,
        "bounded-arithmetic-fixture-v1".into(),
        config.clone(),
    )
    .unwrap();
    set_arithmetic_fixture_weights(&mut opst);
    set_arithmetic_fixture_weights(&mut sft);
    assert_eq!(opst.student, sft.student);
    let baseline = opst.student.clone();
    let mut backend = BoundedArithmeticFixture {
        model: baseline.clone(),
        seed: 17,
        generated: 0,
        active_question: None,
    };
    let mut seen = BTreeSet::new();

    let curriculum = run_curriculum_round(
        &["addition".into()],
        4,
        FilterMode::PseudoVerificationAndDifficulty,
        2,
        &mut seen,
        &mut backend,
        &ExactAnswerComparator,
    )
    .unwrap();
    assert_eq!(curriculum.counts.generated, 4);
    assert_eq!(curriculum.counts.accepted, 4);
    assert_eq!(curriculum.counts.usage.calls, 24);
    assert_eq!(
        curriculum
            .rows
            .iter()
            .map(|row| row.question.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
        4
    );
    let training = curriculum.training_problems();
    let opst_report = opst
        .train_curriculum_round(TrainingObjective::OpstSkewJs, &curriculum, 1)
        .unwrap();
    let sft_report = sft
        .train_curriculum_round(TrainingObjective::SftGeneratedAnswer, &curriculum, 1)
        .unwrap();
    assert_eq!(opst_report.examples, sft_report.examples);
    assert_eq!(opst_report.steps, sft_report.steps);
    assert_eq!(opst_report.unmasked_tokens, sft_report.unmasked_tokens);
    assert_eq!(opst_report.unmasked_tokens, (training.len() * 2) as u64);

    let heldout_addition = vec![
        TrainingProblem {
            id: "heldout-add-2-2".into(),
            question: "add 2 plus 2".into(),
            rationale: String::new(),
            candidate_answer: "4".into(),
        },
        TrainingProblem {
            id: "heldout-add-1-3".into(),
            question: "add 1 plus 3".into(),
            rationale: String::new(),
            candidate_answer: "4".into(),
        },
    ];
    let out_of_domain_subtraction = vec![
        TrainingProblem {
            id: "ood-subtract-4-4".into(),
            question: "subtract 4 minus 4".into(),
            rationale: String::new(),
            candidate_answer: "0".into(),
        },
        TrainingProblem {
            id: "ood-subtract-3-3".into(),
            question: "subtract 3 minus 3".into(),
            rationale: String::new(),
            candidate_answer: "0".into(),
        },
    ];
    assert!(heldout_addition
        .iter()
        .chain(&out_of_domain_subtraction)
        .all(|case| training
            .iter()
            .all(|problem| problem.question != case.question)));
    let heldout = fixture_comparison_rows(
        &baseline,
        opst.evaluation_model(),
        sft.evaluation_model(),
        &heldout_addition,
    );
    let out_of_domain = fixture_comparison_rows(
        &baseline,
        opst.evaluation_model(),
        sft.evaluation_model(),
        &out_of_domain_subtraction,
    );
    for summary in [&heldout, &out_of_domain] {
        for case in summary["cases"].as_array().unwrap() {
            assert!(case["baseline_nll"].as_f64().unwrap().is_finite());
            assert!(case["opst_nll"].as_f64().unwrap().is_finite());
            assert!(case["sft_nll"].as_f64().unwrap().is_finite());
        }
    }

    println!(
        "OPST_CPU_FIXTURE_AB={}",
        serde_json::to_string(&serde_json::json!({
            "seed": 17,
            "generated_questions": curriculum.rows.iter().map(|row| &row.question).collect::<Vec<_>>(),
            "selected_problems": curriculum.counts.accepted,
            "generation_and_selection_calls": curriculum.counts.usage.calls,
            "training_budget": {
                "opst_tokens": opst_report.unmasked_tokens,
                "sft_tokens": sft_report.unmasked_tokens,
                "opst_loss": opst_report.mean_loss,
                "sft_loss": sft_report.mean_loss,
                "equal": opst_report.unmasked_tokens == sft_report.unmasked_tokens
            },
            "heldout_in_domain": heldout,
            "out_of_domain": out_of_domain
        }))
        .unwrap()
    );
    assert_eq!(heldout["cases"].as_array().unwrap().len(), 2);
    assert_eq!(out_of_domain["cases"].as_array().unwrap().len(), 2);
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
