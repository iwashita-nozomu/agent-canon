// @dependency-start
// contract implementation
// responsibility Owns the explicit OPST curriculum selection and local CPU training APIs.
// upstream design ../../../../../agents/skills/empirical-prompt-tuning.md optional synthetic curriculum handoff
// upstream design ../../../../../agents/skills/research-workflow.md selection and final-evaluation separation
// upstream design ../../../../../documents/design/opst-implementation.md OPST method and backend limitations
// downstream implementation main.rs exposes the explicit `opst` command
// downstream implementation ../tests/opst_native.rs validates curriculum isolation and training state
// @dependency-end

//! OPST curriculum and training primitives.
//!
//! The curriculum API accepts an explicit backend that owns generation, fresh-context
//! verification, paraphrase, and student rollouts. The answer-free scenario projection
//! is the only value intended for the existing read-only skill evaluator. The CPU model
//! below is a small trainable reference backend for correctness fixtures; it is not a
//! pretrained language model and its results do not establish OPST effectiveness.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::io::Read;
use std::path::Path;
type TokenizedProblem = (String, Vec<usize>, Vec<usize>, Vec<usize>);

pub const CHECKPOINT_VERSION: u32 = 1;
pub const DEFAULT_SKEW_ALPHA: f64 = 0.8;
pub const DEFAULT_EMA_RATE: f64 = 0.05;
const MAX_CURRICULUM_TOPICS: usize = 8;
const MAX_GENERATIONS_PER_TOPIC: usize = 8;
const MAX_GENERATED_PROBLEMS_PER_ROUND: usize = 64;
const MAX_CPU_VOCABULARY: usize = 32;
const MAX_CPU_STEPS_PER_ROUND: usize = 8;
const MAX_CPU_ROUNDS_PER_REQUEST: usize = 8;
const MAX_CPU_NEW_TOKENS: usize = 16;
const MAX_CPU_ROLLOUTS_PER_PROBLEM: usize = 4;
const MAX_CPU_PROBLEMS_PER_ROUND: usize = 8;
const MAX_OPST_JSON_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CallUsage {
    pub calls: u64,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub estimated_cost_microunits: Option<u64>,
}

impl CallUsage {
    fn add(&mut self, other: &Self) {
        self.calls = self.calls.saturating_add(other.calls);
        self.input_tokens = add_optional(self.input_tokens, other.input_tokens);
        self.output_tokens = add_optional(self.output_tokens, other.output_tokens);
        self.estimated_cost_microunits = add_optional(
            self.estimated_cost_microunits,
            other.estimated_cost_microunits,
        );
    }
}

fn add_optional(left: Option<u64>, right: Option<u64>) -> Option<u64> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.saturating_add(right)),
        _ => None,
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct BackendValue<T> {
    pub value: T,
    pub usage: CallUsage,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CurriculumProvenance {
    pub backend_id: String,
    pub model_id: String,
    pub model_revision: String,
    pub prompt_template_digest: String,
    pub seed: u64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct GeneratedProblem {
    pub question: String,
    pub rationale: String,
    pub answer: String,
}

/// Calls that create or verify curriculum data. Separate method arguments enforce that
/// solver calls receive the question only; privileged information is returned only by
/// `generate` and is not accepted by either solver method.
pub trait CurriculumBackend {
    fn provenance(&self) -> CurriculumProvenance;
    fn generate(&mut self, topic: &str) -> Result<BackendValue<GeneratedProblem>, String>;
    fn solve_fresh(&mut self, question: &str) -> Result<BackendValue<String>, String>;
    fn paraphrase(&mut self, question: &str) -> Result<BackendValue<String>, String>;
    fn solve_paraphrase(
        &mut self,
        paraphrased_question: &str,
    ) -> Result<BackendValue<String>, String>;
    fn student_rollouts(
        &mut self,
        question: &str,
        rollout_count: usize,
    ) -> Result<BackendValue<Vec<String>>, String>;

    fn independent_oracle(
        &mut self,
        _question: &str,
    ) -> Result<Option<BackendValue<String>>, String> {
        Ok(None)
    }
}

/// Equality is a task-owned operation. The built-in comparator uses exact byte equality
/// and does not normalize text.
pub trait AnswerComparator {
    fn equivalent(&self, expected: &str, observed: &str) -> bool;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ExactAnswerComparator;

impl AnswerComparator for ExactAnswerComparator {
    fn equivalent(&self, expected: &str, observed: &str) -> bool {
        expected == observed
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterMode {
    NoFilter,
    PseudoVerificationOnly,
    PseudoVerificationAndDifficulty,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectionReason {
    EmptyQuestion,
    EmptyCandidateAnswer,
    FreshContextAnswerMismatch,
    ParaphraseAnswerMismatch,
    StudentAlreadyAnswersEveryRollout,
    DuplicateWithinOrAcrossRounds,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Consensus {
    pub matching_rollouts: usize,
    pub total_rollouts: usize,
}

impl Consensus {
    pub fn fraction(&self) -> Option<f64> {
        if self.total_rollouts == 0 || self.matching_rollouts > self.total_rollouts {
            None
        } else {
            Some(self.matching_rollouts as f64 / self.total_rollouts as f64)
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CurriculumRow {
    pub id: String,
    pub topic: String,
    pub question: String,
    pub rationale: String,
    pub candidate_answer: String,
    pub fresh_context_answer: Option<String>,
    pub paraphrased_question: Option<String>,
    pub paraphrase_answer: Option<String>,
    pub student_rollout_answers: Vec<String>,
    /// When supplied by an independent task oracle, this is reported separately from
    /// self-consistency and is never used to rewrite the candidate answer.
    pub oracle_answer: Option<String>,
    pub oracle_matches_candidate: Option<bool>,
    pub consensus: Option<Consensus>,
    pub accepted: bool,
    pub rejection: Option<RejectionReason>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SkillEvaluationScenario {
    pub scenario_id: String,
    pub task: String,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct CurriculumCounts {
    pub generation_attempts: u64,
    pub generated: u64,
    pub malformed: u64,
    pub duplicate: u64,
    pub pseudo_verification_rejected: u64,
    pub too_easy: u64,
    pub accepted: u64,
    pub oracle_disagreements: u64,
    pub usage: CallUsage,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CurriculumReport {
    pub schema_version: u32,
    pub filter_mode: FilterMode,
    pub provenance: CurriculumProvenance,
    pub rows: Vec<CurriculumRow>,
    /// Contains question text only. Candidate answers and privileged information stay
    /// in `rows`, outside the read-only evaluator packet.
    pub skill_evaluation_scenarios: Vec<SkillEvaluationScenario>,
    pub counts: CurriculumCounts,
}

impl CurriculumReport {
    pub fn training_problems(&self) -> Vec<TrainingProblem> {
        self.rows
            .iter()
            .filter(|row| row.accepted)
            .map(|row| TrainingProblem {
                id: row.id.clone(),
                question: row.question.clone(),
                rationale: row.rationale.clone(),
                candidate_answer: row.candidate_answer.clone(),
            })
            .collect()
    }

    pub fn digest(&self) -> Result<String, String> {
        let bytes = serde_json::to_vec(self)
            .map_err(|error| format!("cannot serialize OPST curriculum report: {error}"))?;
        Ok(sha256_hex(&bytes))
    }
}

pub fn run_curriculum_round<B: CurriculumBackend, C: AnswerComparator>(
    topics: &[String],
    generations_per_topic: usize,
    filter_mode: FilterMode,
    rollout_count: usize,
    seen_question_fingerprints: &mut BTreeSet<String>,
    backend: &mut B,
    comparator: &C,
) -> Result<CurriculumReport, String> {
    if topics.is_empty() {
        return Err("curriculum requires at least one topic".into());
    }
    if topics.len() > MAX_CURRICULUM_TOPICS {
        return Err(format!(
            "curriculum supports at most {MAX_CURRICULUM_TOPICS} topics per round"
        ));
    }
    if generations_per_topic == 0 {
        return Err("generations_per_topic must be greater than zero".into());
    }
    if generations_per_topic > MAX_GENERATIONS_PER_TOPIC
        || topics.len() * generations_per_topic > MAX_GENERATED_PROBLEMS_PER_ROUND
    {
        return Err("curriculum generation request exceeds the bounded per-round limit".into());
    }
    if rollout_count > MAX_CPU_ROLLOUTS_PER_PROBLEM {
        return Err(format!(
            "curriculum supports at most {MAX_CPU_ROLLOUTS_PER_PROBLEM} rollouts per problem"
        ));
    }
    if filter_mode == FilterMode::PseudoVerificationAndDifficulty && rollout_count == 0 {
        return Err("difficulty filtering requires at least one student rollout".into());
    }
    let provenance = backend.provenance();
    if provenance.backend_id.trim().is_empty()
        || provenance.model_id.trim().is_empty()
        || provenance.model_revision.trim().is_empty()
        || !is_sha256_hex(&provenance.prompt_template_digest)
    {
        return Err(
            "curriculum backend provenance must identify backend, model, revision, and a SHA-256 prompt digest"
                .into(),
        );
    }

    let mut rows = Vec::new();
    let mut counts = CurriculumCounts {
        usage: CallUsage {
            calls: 0,
            input_tokens: Some(0),
            output_tokens: Some(0),
            estimated_cost_microunits: Some(0),
        },
        ..Default::default()
    };
    for topic in topics {
        if topic.trim().is_empty() {
            return Err("topic must not be empty".into());
        }
        for _ in 0..generations_per_topic {
            counts.generation_attempts = counts.generation_attempts.saturating_add(1);
            let generated = backend.generate(topic)?;
            counts.usage.add(&generated.usage);
            counts.generated = counts.generated.saturating_add(1);
            let mut row = CurriculumRow {
                id: String::new(),
                topic: topic.clone(),
                question: generated.value.question,
                rationale: generated.value.rationale,
                candidate_answer: generated.value.answer,
                fresh_context_answer: None,
                paraphrased_question: None,
                paraphrase_answer: None,
                student_rollout_answers: Vec::new(),
                oracle_answer: None,
                oracle_matches_candidate: None,
                consensus: None,
                accepted: false,
                rejection: None,
            };
            if row.question.trim().is_empty() {
                row.rejection = Some(RejectionReason::EmptyQuestion);
                counts.malformed = counts.malformed.saturating_add(1);
                rows.push(row);
                continue;
            }
            if row.candidate_answer.trim().is_empty() {
                row.rejection = Some(RejectionReason::EmptyCandidateAnswer);
                counts.malformed = counts.malformed.saturating_add(1);
                rows.push(row);
                continue;
            }
            row.id = question_id(&row.topic, &row.question);
            if !seen_question_fingerprints.insert(row.id.clone()) {
                row.rejection = Some(RejectionReason::DuplicateWithinOrAcrossRounds);
                counts.duplicate = counts.duplicate.saturating_add(1);
                rows.push(row);
                continue;
            }

            if let Some(oracle) = backend.independent_oracle(&row.question)? {
                counts.usage.add(&oracle.usage);
                row.oracle_matches_candidate =
                    Some(comparator.equivalent(&row.candidate_answer, &oracle.value));
                row.oracle_answer = Some(oracle.value);
                if row.oracle_matches_candidate == Some(false) {
                    counts.oracle_disagreements = counts.oracle_disagreements.saturating_add(1);
                }
            }

            if filter_mode != FilterMode::NoFilter {
                let fresh = backend.solve_fresh(&row.question)?;
                counts.usage.add(&fresh.usage);
                row.fresh_context_answer = Some(fresh.value);
                if !comparator.equivalent(
                    &row.candidate_answer,
                    row.fresh_context_answer.as_deref().unwrap_or_default(),
                ) {
                    row.rejection = Some(RejectionReason::FreshContextAnswerMismatch);
                    counts.pseudo_verification_rejected =
                        counts.pseudo_verification_rejected.saturating_add(1);
                    rows.push(row);
                    continue;
                }

                let paraphrase = backend.paraphrase(&row.question)?;
                counts.usage.add(&paraphrase.usage);
                if paraphrase.value.trim().is_empty() {
                    row.rejection = Some(RejectionReason::ParaphraseAnswerMismatch);
                    counts.pseudo_verification_rejected =
                        counts.pseudo_verification_rejected.saturating_add(1);
                    rows.push(row);
                    continue;
                }
                row.paraphrased_question = Some(paraphrase.value.clone());
                let paraphrase_answer = backend.solve_paraphrase(&paraphrase.value)?;
                counts.usage.add(&paraphrase_answer.usage);
                row.paraphrase_answer = Some(paraphrase_answer.value);
                if !comparator.equivalent(
                    &row.candidate_answer,
                    row.paraphrase_answer.as_deref().unwrap_or_default(),
                ) {
                    row.rejection = Some(RejectionReason::ParaphraseAnswerMismatch);
                    counts.pseudo_verification_rejected =
                        counts.pseudo_verification_rejected.saturating_add(1);
                    rows.push(row);
                    continue;
                }
            }

            if filter_mode == FilterMode::PseudoVerificationAndDifficulty {
                let rollouts = backend.student_rollouts(&row.question, rollout_count)?;
                counts.usage.add(&rollouts.usage);
                if rollouts.value.len() != rollout_count {
                    return Err(format!(
                        "backend returned {} student rollouts; expected {rollout_count}",
                        rollouts.value.len()
                    ));
                }
                let correct = rollouts
                    .value
                    .iter()
                    .filter(|answer| comparator.equivalent(&row.candidate_answer, answer))
                    .count();
                row.consensus = Some(Consensus {
                    matching_rollouts: correct,
                    total_rollouts: rollout_count,
                });
                row.student_rollout_answers = rollouts.value;
                if correct == rollout_count {
                    row.rejection = Some(RejectionReason::StudentAlreadyAnswersEveryRollout);
                    counts.too_easy = counts.too_easy.saturating_add(1);
                    rows.push(row);
                    continue;
                }
            }

            row.accepted = true;
            counts.accepted = counts.accepted.saturating_add(1);
            rows.push(row);
        }
    }
    let skill_evaluation_scenarios = rows
        .iter()
        .filter(|row| row.accepted)
        .map(|row| SkillEvaluationScenario {
            scenario_id: row.id.clone(),
            task: row.question.clone(),
        })
        .collect();
    Ok(CurriculumReport {
        schema_version: 1,
        filter_mode,
        provenance,
        rows,
        skill_evaluation_scenarios,
        counts,
    })
}

fn question_id(_topic: &str, question: &str) -> String {
    let mut digest = Sha256::new();
    digest.update((question.len() as u64).to_le_bytes());
    digest.update(question.as_bytes());
    hex_bytes(&digest.finalize())
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex_bytes(&Sha256::digest(bytes))
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TrainingProblem {
    pub id: String,
    pub question: String,
    pub rationale: String,
    pub candidate_answer: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrainingObjective {
    OpstSkewJs,
    SftGeneratedAnswer,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct OpstTrainingConfig {
    pub skew_alpha: f64,
    pub ema_rate: f64,
    pub learning_rate: f64,
    pub adam_beta1: f64,
    pub adam_beta2: f64,
    pub adam_epsilon: f64,
    pub weight_decay: f64,
    pub max_new_tokens: usize,
}

impl OpstTrainingConfig {
    pub fn cpu_fixture() -> Self {
        Self {
            skew_alpha: DEFAULT_SKEW_ALPHA,
            ema_rate: DEFAULT_EMA_RATE,
            learning_rate: 0.01,
            adam_beta1: 0.9,
            adam_beta2: 0.999,
            adam_epsilon: 1e-8,
            weight_decay: 0.0,
            max_new_tokens: 8,
        }
    }

    fn validate(&self) -> Result<(), String> {
        if !self.skew_alpha.is_finite() || !(0.0 < self.skew_alpha && self.skew_alpha < 1.0) {
            return Err("skew_alpha must be finite and strictly between zero and one".into());
        }
        if !self.ema_rate.is_finite() || !(0.0 < self.ema_rate && self.ema_rate <= 1.0) {
            return Err("ema_rate must be finite and in (0, 1]".into());
        }
        if !self.learning_rate.is_finite() || self.learning_rate <= 0.0 {
            return Err("learning_rate must be finite and greater than zero".into());
        }
        if !self.adam_beta1.is_finite() || !(0.0 <= self.adam_beta1 && self.adam_beta1 < 1.0) {
            return Err("adam_beta1 must be finite and in [0, 1)".into());
        }
        if !self.adam_beta2.is_finite() || !(0.0 <= self.adam_beta2 && self.adam_beta2 < 1.0) {
            return Err("adam_beta2 must be finite and in [0, 1)".into());
        }
        if !self.adam_epsilon.is_finite() || self.adam_epsilon <= 0.0 {
            return Err("adam_epsilon must be finite and greater than zero".into());
        }
        if !self.weight_decay.is_finite() || self.weight_decay < 0.0 {
            return Err("weight_decay must be finite and non-negative".into());
        }
        if self.max_new_tokens == 0 {
            return Err("max_new_tokens must be greater than zero".into());
        }
        if self.max_new_tokens > MAX_CPU_NEW_TOKENS {
            return Err(format!(
                "CPU fixture supports at most {MAX_CPU_NEW_TOKENS} generated tokens"
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CpuLinearCausalLm {
    pub vocabulary: Vec<String>,
    pub eos_token_id: usize,
    pub bos_token_id: usize,
    /// Row-major matrix with shape `[vocabulary_size, 3 * vocabulary_size + 1]`.
    pub weights: Vec<f64>,
    pub bias: Vec<f64>,
}

impl CpuLinearCausalLm {
    pub fn new(vocabulary: Vec<String>, seed: u64) -> Result<Self, String> {
        if vocabulary.len() < 2 || vocabulary.len() > MAX_CPU_VOCABULARY {
            return Err(format!(
                "CPU fixture vocabulary must contain 2..={MAX_CPU_VOCABULARY} tokens"
            ));
        }
        let mut unique = BTreeSet::new();
        if vocabulary
            .iter()
            .any(|token| token.is_empty() || !unique.insert(token.clone()))
        {
            return Err("vocabulary tokens must be non-empty and unique".into());
        }
        if vocabulary.iter().any(|token| token == "<|bos|>") {
            return Err("<|bos|> is an input sentinel and must not be an output token".into());
        }
        let eos_token_id = vocabulary
            .iter()
            .position(|token| token == "<|eos|>")
            .ok_or_else(|| "vocabulary must include <|eos|>".to_owned())?;
        let bos_token_id = vocabulary.len();
        let input_width = vocabulary.len() * 3 + 1;
        let limit = (6.0 / (input_width + vocabulary.len()) as f64).sqrt();
        let mut random = SplitMix64 { state: seed };
        let weights = (0..vocabulary.len() * input_width)
            .map(|_| (random.unit_f64() * 2.0 - 1.0) * limit)
            .collect();
        Ok(Self {
            bias: vec![0.0; vocabulary.len()],
            vocabulary,
            eos_token_id,
            bos_token_id,
            weights,
        })
    }

    fn validate(&self) -> Result<(), String> {
        let size = self.vocabulary.len();
        if size < 2
            || self.eos_token_id >= size
            || self.bos_token_id != size
            || self.weights.len() != size * (size * 3 + 1)
            || self.bias.len() != size
        {
            return Err("invalid CPU causal model shape or special token id".into());
        }
        if self.vocabulary.get(self.eos_token_id).map(String::as_str) != Some("<|eos|>")
            || self.vocabulary.iter().any(|token| token == "<|bos|>")
        {
            return Err("CPU causal model special token ids do not match its vocabulary".into());
        }
        if self
            .weights
            .iter()
            .chain(&self.bias)
            .any(|value| !value.is_finite())
        {
            return Err("CPU causal model parameters must be finite".into());
        }
        Ok(())
    }

    pub fn encode(&self, text: &str) -> Result<Vec<usize>, String> {
        let token_ids = self
            .vocabulary
            .iter()
            .enumerate()
            .map(|(id, token)| (token.as_str(), id))
            .collect::<std::collections::HashMap<_, _>>();
        text.split_whitespace()
            .map(|token| {
                token_ids.get(token).copied().ok_or_else(|| {
                    format!("token is missing from the explicit vocabulary: {token}")
                })
            })
            .collect()
    }

    pub fn decode(&self, token_ids: &[usize]) -> Result<String, String> {
        let mut decoded = Vec::new();
        for id in token_ids {
            let token = self
                .vocabulary
                .get(*id)
                .ok_or_else(|| format!("invalid generated token id: {id}"))?;
            if token != "<|eos|>" {
                decoded.push(token.clone());
            }
        }
        Ok(decoded.join(" "))
    }

    pub fn generate_text(
        &self,
        question: &str,
        max_new_tokens: usize,
        seed: u64,
    ) -> Result<String, String> {
        if max_new_tokens == 0 || max_new_tokens > MAX_CPU_NEW_TOKENS {
            return Err(format!(
                "CPU fixture generation length must be in 1..={MAX_CPU_NEW_TOKENS}"
            ));
        }
        let mut random = SplitMix64 { state: seed };
        let rollout = sample_rollout(self, &self.encode(question)?, max_new_tokens, &mut random)?;
        let token_ids = rollout
            .targets
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>();
        self.decode(&token_ids)
    }

    pub fn student_next_token_logits(
        &self,
        question: &str,
        generated_prefix: &str,
    ) -> Result<Vec<f64>, String> {
        self.logits(
            &self.encode(question)?,
            &[],
            &self.encode(generated_prefix)?,
        )
    }

    pub fn teacher_next_token_logits(
        &self,
        question: &str,
        privileged_information: &str,
        generated_prefix: &str,
    ) -> Result<Vec<f64>, String> {
        self.logits(
            &self.encode(question)?,
            &self.encode(privileged_information)?,
            &self.encode(generated_prefix)?,
        )
    }

    fn logits(
        &self,
        question: &[usize],
        privileged: &[usize],
        prefix: &[usize],
    ) -> Result<Vec<f64>, String> {
        let size = self.vocabulary.len();
        let mut features = vec![0.0; 3 * size + 1];
        for id in question {
            let slot = features
                .get_mut(*id)
                .ok_or_else(|| format!("question token id out of range: {id}"))?;
            *slot += 1.0;
        }
        for id in privileged {
            let slot = features
                .get_mut(size + *id)
                .ok_or_else(|| format!("privileged token id out of range: {id}"))?;
            *slot += 1.0;
        }
        let previous = prefix.last().copied().unwrap_or(self.bos_token_id);
        let slot = features
            .get_mut(2 * size + previous)
            .ok_or_else(|| format!("prefix token id out of range: {previous}"))?;
        *slot = 1.0;
        let mut logits = self.bias.clone();
        for (row, output) in logits.iter_mut().enumerate() {
            let start = row * features.len();
            *output += self.weights[start..start + features.len()]
                .iter()
                .zip(&features)
                .map(|(weight, feature)| weight * feature)
                .sum::<f64>();
        }
        if logits.iter().any(|value| !value.is_finite()) {
            return Err("model produced a non-finite logit".into());
        }
        Ok(logits)
    }

    fn apply_logit_gradients(
        &mut self,
        gradients: &[LogitGradient],
        optimizer: &mut AdamWState,
        config: &OpstTrainingConfig,
    ) -> Result<(), String> {
        if gradients.is_empty() {
            return Err("training batch has no unmasked token targets".into());
        }
        let size = self.vocabulary.len();
        let width = size * 3 + 1;
        let mut weight_gradient = vec![0.0; size * width];
        let mut bias_gradient = vec![0.0; size];
        for item in gradients {
            if item.gradient.len() != size {
                return Err("logit gradient dimension does not match vocabulary".into());
            }
            let mut features = vec![0.0; width];
            for id in &item.question {
                let slot = features
                    .get_mut(*id)
                    .ok_or_else(|| format!("question token id out of range: {id}"))?;
                *slot += 1.0;
            }
            for id in &item.privileged {
                let slot = features
                    .get_mut(size + *id)
                    .ok_or_else(|| format!("privileged token id out of range: {id}"))?;
                *slot += 1.0;
            }
            let previous = item.prefix.last().copied().unwrap_or(self.bos_token_id);
            let slot = features
                .get_mut(2 * size + previous)
                .ok_or_else(|| format!("prefix token id out of range: {previous}"))?;
            *slot = 1.0;
            for (output, bias) in bias_gradient.iter_mut().enumerate() {
                let delta = item.gradient[output];
                *bias += delta;
                let row = output * width;
                for input in 0..width {
                    weight_gradient[row + input] += delta * features[input];
                }
            }
        }
        optimizer.step = optimizer
            .step
            .checked_add(1)
            .ok_or_else(|| "AdamW step counter overflow".to_owned())?;
        adamw_update(
            &mut self.weights,
            &weight_gradient,
            &mut optimizer.weight_first,
            &mut optimizer.weight_second,
            optimizer.step,
            config,
        );
        adamw_update(
            &mut self.bias,
            &bias_gradient,
            &mut optimizer.bias_first,
            &mut optimizer.bias_second,
            optimizer.step,
            config,
        );
        self.validate()
    }

    fn ema_from(&mut self, student: &Self, rate: f64) -> Result<(), String> {
        if self.vocabulary != student.vocabulary
            || self.eos_token_id != student.eos_token_id
            || self.bos_token_id != student.bos_token_id
            || self.weights.len() != student.weights.len()
        {
            return Err("EMA models have different architectures".into());
        }
        for (teacher, student) in self.weights.iter_mut().zip(&student.weights) {
            *teacher = (1.0 - rate) * *teacher + rate * *student;
        }
        for (teacher, student) in self.bias.iter_mut().zip(&student.bias) {
            *teacher = (1.0 - rate) * *teacher + rate * *student;
        }
        self.validate()
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AdamWState {
    pub step: u64,
    pub weight_first: Vec<f64>,
    pub weight_second: Vec<f64>,
    pub bias_first: Vec<f64>,
    pub bias_second: Vec<f64>,
}

impl AdamWState {
    fn new(model: &CpuLinearCausalLm) -> Self {
        Self {
            step: 0,
            weight_first: vec![0.0; model.weights.len()],
            weight_second: vec![0.0; model.weights.len()],
            bias_first: vec![0.0; model.bias.len()],
            bias_second: vec![0.0; model.bias.len()],
        }
    }

    fn validate(&self, model: &CpuLinearCausalLm) -> Result<(), String> {
        if self.weight_first.len() != model.weights.len()
            || self.weight_second.len() != model.weights.len()
            || self.bias_first.len() != model.bias.len()
            || self.bias_second.len() != model.bias.len()
            || self
                .weight_first
                .iter()
                .chain(&self.weight_second)
                .chain(&self.bias_first)
                .chain(&self.bias_second)
                .any(|value| !value.is_finite())
        {
            return Err("invalid AdamW checkpoint state".into());
        }
        Ok(())
    }
}

fn adamw_update(
    parameters: &mut [f64],
    gradients: &[f64],
    first: &mut [f64],
    second: &mut [f64],
    step: u64,
    config: &OpstTrainingConfig,
) {
    let first_correction = 1.0 - config.adam_beta1.powf(step as f64);
    let second_correction = 1.0 - config.adam_beta2.powf(step as f64);
    for index in 0..parameters.len() {
        first[index] =
            config.adam_beta1 * first[index] + (1.0 - config.adam_beta1) * gradients[index];
        second[index] = config.adam_beta2 * second[index]
            + (1.0 - config.adam_beta2) * gradients[index] * gradients[index];
        let first_hat = first[index] / first_correction;
        let second_hat = second[index] / second_correction;
        parameters[index] -= config.learning_rate
            * (first_hat / (second_hat.sqrt() + config.adam_epsilon)
                + config.weight_decay * parameters[index]);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpstCheckpoint {
    pub version: u32,
    pub curriculum_digest: String,
    pub config: OpstTrainingConfig,
    pub student: CpuLinearCausalLm,
    pub teacher: CpuLinearCausalLm,
    pub optimizer: AdamWState,
    pub random_state: u64,
    pub completed_rounds: u64,
    pub completed_steps: u64,
    pub seen_problem_ids: BTreeSet<String>,
    pub curriculum_round_digests: Vec<String>,
}

// JSON stores optimizer/model floats as bits so restart preserves the exact
// next-step state without changing shared JSON parser settings.
#[derive(Deserialize, Serialize)]
struct CheckpointConfig {
    skew_alpha_bits: u64,
    ema_rate_bits: u64,
    learning_rate_bits: u64,
    adam_beta1_bits: u64,
    adam_beta2_bits: u64,
    adam_epsilon_bits: u64,
    weight_decay_bits: u64,
    max_new_tokens: usize,
}

impl From<&OpstTrainingConfig> for CheckpointConfig {
    fn from(config: &OpstTrainingConfig) -> Self {
        Self {
            skew_alpha_bits: config.skew_alpha.to_bits(),
            ema_rate_bits: config.ema_rate.to_bits(),
            learning_rate_bits: config.learning_rate.to_bits(),
            adam_beta1_bits: config.adam_beta1.to_bits(),
            adam_beta2_bits: config.adam_beta2.to_bits(),
            adam_epsilon_bits: config.adam_epsilon.to_bits(),
            weight_decay_bits: config.weight_decay.to_bits(),
            max_new_tokens: config.max_new_tokens,
        }
    }
}

impl From<CheckpointConfig> for OpstTrainingConfig {
    fn from(config: CheckpointConfig) -> Self {
        Self {
            skew_alpha: f64::from_bits(config.skew_alpha_bits),
            ema_rate: f64::from_bits(config.ema_rate_bits),
            learning_rate: f64::from_bits(config.learning_rate_bits),
            adam_beta1: f64::from_bits(config.adam_beta1_bits),
            adam_beta2: f64::from_bits(config.adam_beta2_bits),
            adam_epsilon: f64::from_bits(config.adam_epsilon_bits),
            weight_decay: f64::from_bits(config.weight_decay_bits),
            max_new_tokens: config.max_new_tokens,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct CheckpointModel {
    vocabulary: Vec<String>,
    eos_token_id: usize,
    bos_token_id: usize,
    weight_bits: Vec<u64>,
    bias_bits: Vec<u64>,
}

impl From<&CpuLinearCausalLm> for CheckpointModel {
    fn from(model: &CpuLinearCausalLm) -> Self {
        Self {
            vocabulary: model.vocabulary.clone(),
            eos_token_id: model.eos_token_id,
            bos_token_id: model.bos_token_id,
            weight_bits: model.weights.iter().map(|value| value.to_bits()).collect(),
            bias_bits: model.bias.iter().map(|value| value.to_bits()).collect(),
        }
    }
}

impl From<CheckpointModel> for CpuLinearCausalLm {
    fn from(model: CheckpointModel) -> Self {
        Self {
            vocabulary: model.vocabulary,
            eos_token_id: model.eos_token_id,
            bos_token_id: model.bos_token_id,
            weights: model.weight_bits.into_iter().map(f64::from_bits).collect(),
            bias: model.bias_bits.into_iter().map(f64::from_bits).collect(),
        }
    }
}

#[derive(Deserialize, Serialize)]
struct CheckpointOptimizer {
    step: u64,
    weight_first_bits: Vec<u64>,
    weight_second_bits: Vec<u64>,
    bias_first_bits: Vec<u64>,
    bias_second_bits: Vec<u64>,
}

impl From<&AdamWState> for CheckpointOptimizer {
    fn from(optimizer: &AdamWState) -> Self {
        Self {
            step: optimizer.step,
            weight_first_bits: optimizer
                .weight_first
                .iter()
                .map(|value| value.to_bits())
                .collect(),
            weight_second_bits: optimizer
                .weight_second
                .iter()
                .map(|value| value.to_bits())
                .collect(),
            bias_first_bits: optimizer
                .bias_first
                .iter()
                .map(|value| value.to_bits())
                .collect(),
            bias_second_bits: optimizer
                .bias_second
                .iter()
                .map(|value| value.to_bits())
                .collect(),
        }
    }
}

impl From<CheckpointOptimizer> for AdamWState {
    fn from(optimizer: CheckpointOptimizer) -> Self {
        Self {
            step: optimizer.step,
            weight_first: optimizer
                .weight_first_bits
                .into_iter()
                .map(f64::from_bits)
                .collect(),
            weight_second: optimizer
                .weight_second_bits
                .into_iter()
                .map(f64::from_bits)
                .collect(),
            bias_first: optimizer
                .bias_first_bits
                .into_iter()
                .map(f64::from_bits)
                .collect(),
            bias_second: optimizer
                .bias_second_bits
                .into_iter()
                .map(f64::from_bits)
                .collect(),
        }
    }
}

#[derive(Deserialize, Serialize)]
struct CheckpointFile {
    version: u32,
    curriculum_digest: String,
    config: CheckpointConfig,
    student: CheckpointModel,
    teacher: CheckpointModel,
    optimizer: CheckpointOptimizer,
    random_state: u64,
    completed_rounds: u64,
    completed_steps: u64,
    seen_problem_ids: BTreeSet<String>,
    curriculum_round_digests: Vec<String>,
}

impl From<&OpstCheckpoint> for CheckpointFile {
    fn from(checkpoint: &OpstCheckpoint) -> Self {
        Self {
            version: checkpoint.version,
            curriculum_digest: checkpoint.curriculum_digest.clone(),
            config: CheckpointConfig::from(&checkpoint.config),
            student: CheckpointModel::from(&checkpoint.student),
            teacher: CheckpointModel::from(&checkpoint.teacher),
            optimizer: CheckpointOptimizer::from(&checkpoint.optimizer),
            random_state: checkpoint.random_state,
            completed_rounds: checkpoint.completed_rounds,
            completed_steps: checkpoint.completed_steps,
            seen_problem_ids: checkpoint.seen_problem_ids.clone(),
            curriculum_round_digests: checkpoint.curriculum_round_digests.clone(),
        }
    }
}

impl From<CheckpointFile> for OpstCheckpoint {
    fn from(file: CheckpointFile) -> Self {
        Self {
            version: file.version,
            curriculum_digest: file.curriculum_digest,
            config: file.config.into(),
            student: file.student.into(),
            teacher: file.teacher.into(),
            optimizer: file.optimizer.into(),
            random_state: file.random_state,
            completed_rounds: file.completed_rounds,
            completed_steps: file.completed_steps,
            seen_problem_ids: file.seen_problem_ids,
            curriculum_round_digests: file.curriculum_round_digests,
        }
    }
}

impl OpstCheckpoint {
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec_pretty(&CheckpointFile::from(self))
            .map_err(|error| format!("cannot serialize OPST checkpoint: {error}"))
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Result<Self, String> {
        let file: CheckpointFile = serde_json::from_slice(bytes)
            .map_err(|error| format!("cannot parse OPST checkpoint: {error}"))?;
        let checkpoint = Self::from(file);
        checkpoint.config.validate()?;
        checkpoint.student.validate()?;
        checkpoint.teacher.validate()?;
        checkpoint.optimizer.validate(&checkpoint.student)?;
        if checkpoint.version != CHECKPOINT_VERSION
            || checkpoint.completed_steps != checkpoint.optimizer.step
        {
            return Err("invalid or unsupported OPST checkpoint state".into());
        }
        Ok(checkpoint)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct OpstTrainingReport {
    pub objective: TrainingObjective,
    pub round: u64,
    pub steps: u64,
    pub examples: usize,
    pub unmasked_tokens: u64,
    pub mean_loss: f64,
    pub evaluation_target: String,
}

#[derive(Clone, Debug)]
pub struct OpstTrainer {
    pub config: OpstTrainingConfig,
    pub student: CpuLinearCausalLm,
    pub teacher: CpuLinearCausalLm,
    pub optimizer: AdamWState,
    pub random_state: u64,
    pub completed_rounds: u64,
    pub completed_steps: u64,
    pub seen_problem_ids: BTreeSet<String>,
    pub curriculum_round_digests: Vec<String>,
    curriculum_digest: String,
}

#[derive(Clone, Debug)]
struct LogitGradient {
    question: Vec<usize>,
    privileged: Vec<usize>,
    prefix: Vec<usize>,
    gradient: Vec<f64>,
}

#[derive(Clone, Debug)]
struct Rollout {
    targets: Vec<Option<usize>>,
}

#[derive(Clone, Debug)]
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^ (value >> 31)
    }

    fn unit_f64(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / ((1_u64 << 53) as f64))
    }
}

impl OpstTrainer {
    pub fn new(
        vocabulary: Vec<String>,
        seed: u64,
        curriculum_digest: String,
        config: OpstTrainingConfig,
    ) -> Result<Self, String> {
        config.validate()?;
        if curriculum_digest.trim().is_empty() {
            return Err("curriculum_digest must not be empty".into());
        }
        let student = CpuLinearCausalLm::new(vocabulary, seed)?;
        let teacher = student.clone();
        let optimizer = AdamWState::new(&student);
        Ok(Self {
            config,
            student,
            teacher,
            optimizer,
            random_state: seed ^ 0xa0761d6478bd642f,
            completed_rounds: 0,
            completed_steps: 0,
            seen_problem_ids: BTreeSet::new(),
            curriculum_round_digests: Vec::new(),
            curriculum_digest,
        })
    }

    pub fn resume(
        checkpoint: OpstCheckpoint,
        expected_curriculum_digest: &str,
        expected_config: &OpstTrainingConfig,
    ) -> Result<Self, String> {
        if checkpoint.version != CHECKPOINT_VERSION {
            return Err(format!(
                "unsupported OPST checkpoint version: {}",
                checkpoint.version
            ));
        }
        checkpoint.config.validate()?;
        if checkpoint.curriculum_digest != expected_curriculum_digest {
            return Err("checkpoint curriculum digest does not match requested curriculum".into());
        }
        if &checkpoint.config != expected_config {
            return Err(
                "checkpoint training configuration does not match requested configuration".into(),
            );
        }
        checkpoint.student.validate()?;
        checkpoint.teacher.validate()?;
        checkpoint.optimizer.validate(&checkpoint.student)?;
        let digest_count = u64::try_from(checkpoint.curriculum_round_digests.len())
            .map_err(|_| "checkpoint curriculum digest count exceeds u64".to_owned())?;
        if checkpoint.student.vocabulary != checkpoint.teacher.vocabulary
            || checkpoint.completed_steps != checkpoint.optimizer.step
            || digest_count != checkpoint.completed_rounds
        {
            return Err("checkpoint student, teacher, or optimizer state is inconsistent".into());
        }
        Ok(Self {
            config: checkpoint.config,
            student: checkpoint.student,
            teacher: checkpoint.teacher,
            optimizer: checkpoint.optimizer,
            random_state: checkpoint.random_state,
            completed_rounds: checkpoint.completed_rounds,
            completed_steps: checkpoint.completed_steps,
            seen_problem_ids: checkpoint.seen_problem_ids,
            curriculum_round_digests: checkpoint.curriculum_round_digests,
            curriculum_digest: checkpoint.curriculum_digest,
        })
    }

    pub fn checkpoint(&self) -> OpstCheckpoint {
        OpstCheckpoint {
            version: CHECKPOINT_VERSION,
            curriculum_digest: self.curriculum_digest.clone(),
            config: self.config.clone(),
            student: self.student.clone(),
            teacher: self.teacher.clone(),
            optimizer: self.optimizer.clone(),
            random_state: self.random_state,
            completed_rounds: self.completed_rounds,
            completed_steps: self.completed_steps,
            seen_problem_ids: self.seen_problem_ids.clone(),
            curriculum_round_digests: self.curriculum_round_digests.clone(),
        }
    }

    pub fn evaluation_model(&self) -> &CpuLinearCausalLm {
        &self.teacher
    }

    fn train_round(
        &mut self,
        objective: TrainingObjective,
        problems: &[TrainingProblem],
        steps: usize,
    ) -> Result<OpstTrainingReport, String> {
        self.config.validate()?;
        if problems.is_empty() {
            return Err("training round requires at least one selected problem".into());
        }
        if problems.len() > MAX_CPU_PROBLEMS_PER_ROUND {
            return Err(format!(
                "CPU fixture supports at most {MAX_CPU_PROBLEMS_PER_ROUND} problems per round"
            ));
        }
        if steps == 0 {
            return Err("training round requires at least one optimizer step".into());
        }
        if steps > MAX_CPU_STEPS_PER_ROUND {
            return Err(format!(
                "CPU fixture supports at most {MAX_CPU_STEPS_PER_ROUND} steps per round"
            ));
        }
        let mut round_ids = BTreeSet::new();
        let mut encoded = Vec::with_capacity(problems.len());
        for problem in problems {
            if problem.id.trim().is_empty()
                || problem.question.trim().is_empty()
                || problem.candidate_answer.trim().is_empty()
            {
                return Err("training examples require id, question, and candidate answer".into());
            }
            if !round_ids.insert(problem.id.clone()) || self.seen_problem_ids.contains(&problem.id)
            {
                return Err(format!(
                    "duplicate problem id across OPST rounds: {}",
                    problem.id
                ));
            }
            let question = self.student.encode(&problem.question)?;
            let rationale = self.student.encode(&problem.rationale)?;
            let answer = self.student.encode(&problem.candidate_answer)?;
            if answer.is_empty() {
                return Err(format!(
                    "candidate answer has no tokens for problem {}",
                    problem.id
                ));
            }
            encoded.push((problem.id.clone(), question, rationale, answer));
        }

        let completed_steps = self
            .completed_steps
            .checked_add(steps as u64)
            .ok_or_else(|| "OPST completed step counter overflow".to_owned())?;
        let completed_rounds = self
            .completed_rounds
            .checked_add(1)
            .ok_or_else(|| "OPST completed round counter overflow".to_owned())?;
        let original = (
            self.student.clone(),
            self.teacher.clone(),
            self.optimizer.clone(),
            self.random_state,
            self.completed_steps,
        );
        let mut loss_sum = 0.0;
        let mut unmasked_tokens = 0_u64;
        for _ in 0..steps {
            let (loss, tokens) = match self.train_batch(objective, &encoded) {
                Ok(result) => result,
                Err(error) => {
                    self.student = original.0;
                    self.teacher = original.1;
                    self.optimizer = original.2;
                    self.random_state = original.3;
                    self.completed_steps = original.4;
                    return Err(error);
                }
            };
            loss_sum += loss;
            unmasked_tokens = unmasked_tokens.saturating_add(tokens as u64);
            self.completed_steps += 1;
        }
        for (id, _, _, _) in encoded {
            self.seen_problem_ids.insert(id);
        }
        self.completed_rounds = completed_rounds;
        debug_assert_eq!(self.completed_steps, completed_steps);
        Ok(OpstTrainingReport {
            objective,
            round: self.completed_rounds,
            steps: steps as u64,
            examples: problems.len(),
            unmasked_tokens,
            mean_loss: loss_sum / steps as f64,
            evaluation_target: "ema_teacher".into(),
        })
    }

    pub fn train_curriculum_round(
        &mut self,
        objective: TrainingObjective,
        curriculum: &CurriculumReport,
        steps: usize,
    ) -> Result<OpstTrainingReport, String> {
        if curriculum.schema_version != 1 {
            return Err(format!(
                "unsupported OPST curriculum schema version: {}",
                curriculum.schema_version
            ));
        }
        let digest = curriculum.digest()?;
        let problems = curriculum.training_problems();
        if problems.len() != curriculum.counts.accepted as usize {
            return Err("curriculum accepted count does not match accepted rows".into());
        }
        let report = self.train_round(objective, &problems, steps)?;
        self.curriculum_round_digests.push(digest);
        Ok(report)
    }

    fn train_batch(
        &mut self,
        objective: TrainingObjective,
        problems: &[TokenizedProblem],
    ) -> Result<(f64, usize), String> {
        let problem_count = problems.len();
        let rollout_count = 1;
        let mut observations = Vec::new();
        let mut loss_sum = 0.0;
        let mut token_count = 0_usize;
        for (_, question, rationale, answer) in problems {
            for _ in 0..rollout_count {
                let targets = match objective {
                    TrainingObjective::OpstSkewJs => {
                        let mut random = SplitMix64 {
                            state: self.random_state,
                        };
                        let rollout = sample_rollout(
                            &self.student,
                            question,
                            self.config.max_new_tokens,
                            &mut random,
                        )?;
                        self.random_state = random.state;
                        rollout
                    }
                    TrainingObjective::SftGeneratedAnswer => Rollout {
                        targets: answer
                            .iter()
                            .copied()
                            .chain(std::iter::once(self.student.eos_token_id))
                            .map(Some)
                            .collect(),
                    },
                };
                let valid_count = targets
                    .targets
                    .iter()
                    .filter(|target| target.is_some())
                    .count();
                if valid_count == 0 {
                    return Err("rollout produced no unmasked target tokens".into());
                }
                let token_scale = 1.0 / (problem_count * rollout_count * valid_count) as f64;
                let mut prefix = Vec::new();
                for target in &targets.targets {
                    let Some(target) = target else {
                        continue;
                    };
                    let (loss, gradient) = match objective {
                        TrainingObjective::OpstSkewJs => {
                            let student_logits = self.student.logits(question, &[], &prefix)?;
                            // The teacher is read-only while targets are computed. It receives
                            // the candidate rationale and answer; the student receives neither.
                            let mut privileged = rationale.clone();
                            privileged.extend(answer);
                            let teacher_logits =
                                self.teacher.logits(question, &privileged, &prefix)?;
                            skew_js_from_logits(
                                &student_logits,
                                &teacher_logits,
                                self.config.skew_alpha,
                            )?
                        }
                        TrainingObjective::SftGeneratedAnswer => {
                            let logits = self.student.logits(question, &[], &prefix)?;
                            cross_entropy_from_logits(&logits, *target)?
                        }
                    };
                    loss_sum += loss * token_scale;
                    let mut scaled_gradient = gradient;
                    for value in &mut scaled_gradient {
                        *value *= token_scale;
                    }
                    observations.push(LogitGradient {
                        question: question.clone(),
                        privileged: match objective {
                            TrainingObjective::OpstSkewJs => {
                                let mut ids = rationale.clone();
                                ids.extend(answer);
                                ids
                            }
                            TrainingObjective::SftGeneratedAnswer => Vec::new(),
                        },
                        prefix: prefix.clone(),
                        gradient: scaled_gradient,
                    });
                    prefix.push(*target);
                    token_count += 1;
                }
            }
        }
        self.student
            .apply_logit_gradients(&observations, &mut self.optimizer, &self.config)?;
        // The paper's EMA rate is the weight assigned to the new student state.
        self.teacher.ema_from(&self.student, self.config.ema_rate)?;
        if !loss_sum.is_finite() {
            return Err("training batch produced a non-finite loss".into());
        }
        Ok((loss_sum, token_count))
    }
}

fn sample_rollout(
    model: &CpuLinearCausalLm,
    question: &[usize],
    max_new_tokens: usize,
    random: &mut SplitMix64,
) -> Result<Rollout, String> {
    let mut targets = Vec::with_capacity(max_new_tokens);
    let mut prefix = Vec::new();
    let mut stopped = false;
    for _ in 0..max_new_tokens {
        if stopped {
            targets.push(None);
            continue;
        }
        let logits = model.logits(question, &[], &prefix)?;
        let log_probabilities = log_softmax(&logits)?;
        let probabilities = log_probabilities
            .iter()
            .map(|log_probability| log_probability.exp())
            .collect::<Vec<_>>();
        let token = sample_index(&probabilities, random)?;
        targets.push(Some(token));
        prefix.push(token);
        stopped = token == model.eos_token_id;
    }
    Ok(Rollout { targets })
}

fn sample_index(probabilities: &[f64], random: &mut SplitMix64) -> Result<usize, String> {
    let total = probabilities.iter().sum::<f64>();
    if !total.is_finite() || total <= 0.0 {
        return Err("cannot sample from an invalid probability distribution".into());
    }
    let target = random.unit_f64() * total;
    let mut cumulative = 0.0;
    for (index, probability) in probabilities.iter().enumerate() {
        cumulative += probability;
        if target < cumulative {
            return Ok(index);
        }
    }
    probabilities
        .iter()
        .rposition(|probability| *probability > 0.0)
        .ok_or_else(|| "probability distribution has no positive entries".into())
}

fn log_softmax(logits: &[f64]) -> Result<Vec<f64>, String> {
    if logits.is_empty() || logits.iter().any(|value| !value.is_finite()) {
        return Err("log-softmax requires finite, non-empty logits".into());
    }
    let maximum = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let log_partition = maximum
        + logits
            .iter()
            .map(|value| (value - maximum).exp())
            .sum::<f64>()
            .ln();
    Ok(logits.iter().map(|value| value - log_partition).collect())
}

fn log_add_exp(left: f64, right: f64) -> f64 {
    let maximum = left.max(right);
    maximum + ((left - maximum).exp() + (right - maximum).exp()).ln()
}

/// Computes the per-token skewed Jensen–Shannon loss and its exact gradient with
/// respect to the student logits. The teacher log probabilities are constants here.
fn skew_js_from_logits(
    student_logits: &[f64],
    teacher_logits: &[f64],
    alpha: f64,
) -> Result<(f64, Vec<f64>), String> {
    if student_logits.len() != teacher_logits.len() || student_logits.is_empty() {
        return Err("student and teacher logits must have the same non-empty vocabulary".into());
    }
    if !alpha.is_finite() || !(0.0 < alpha && alpha < 1.0) {
        return Err("skew alpha must be finite and strictly between zero and one".into());
    }
    let log_p = log_softmax(student_logits)?;
    let log_q = log_softmax(teacher_logits)?;
    let log_alpha = alpha.ln();
    let log_one_minus_alpha = (1.0 - alpha).ln();
    let mut loss = 0.0;
    let mut probability_gradient = Vec::with_capacity(log_p.len());
    for (student_log_probability, teacher_log_probability) in log_p.iter().zip(&log_q) {
        let log_mixture = log_add_exp(
            log_alpha + student_log_probability,
            log_one_minus_alpha + teacher_log_probability,
        );
        let p = student_log_probability.exp();
        let q = teacher_log_probability.exp();
        let m_ratio_p = (student_log_probability - log_mixture).exp();
        let m_ratio_q = (teacher_log_probability - log_mixture).exp();
        loss += alpha * q * (teacher_log_probability - log_mixture)
            + (1.0 - alpha) * p * (student_log_probability - log_mixture);
        probability_gradient.push(
            (1.0 - alpha) * p * (student_log_probability - log_mixture + 1.0 - alpha * m_ratio_p)
                - alpha * alpha * p * m_ratio_q,
        );
    }
    let weighted_gradient = probability_gradient.iter().sum::<f64>();
    let gradient = probability_gradient
        .iter()
        .zip(&log_p)
        .map(|(weighted, log_probability)| {
            let probability = log_probability.exp();
            weighted - probability * weighted_gradient
        })
        .collect::<Vec<_>>();
    if !loss.is_finite() || gradient.iter().any(|value| !value.is_finite()) {
        return Err("skewed Jensen–Shannon objective produced non-finite values".into());
    }
    Ok((loss, gradient))
}

fn cross_entropy_from_logits(logits: &[f64], target: usize) -> Result<(f64, Vec<f64>), String> {
    let log_probabilities = log_softmax(logits)?;
    if target >= log_probabilities.len() {
        return Err(format!("SFT target token id out of range: {target}"));
    }
    let mut gradient = log_probabilities
        .iter()
        .map(|log_probability| log_probability.exp())
        .collect::<Vec<_>>();
    gradient[target] -= 1.0;
    Ok((-log_probabilities[target], gradient))
}

pub fn load_checkpoint(path: &Path) -> Result<OpstCheckpoint, String> {
    let file = std::fs::File::open(path)
        .map_err(|error| format!("cannot open OPST checkpoint {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    let mut limited = file.take((MAX_OPST_JSON_BYTES + 1) as u64);
    limited
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read OPST checkpoint {}: {error}", path.display()))?;
    if bytes.len() > MAX_OPST_JSON_BYTES {
        return Err(format!(
            "OPST checkpoint exceeds the {} byte input limit",
            MAX_OPST_JSON_BYTES
        ));
    }
    OpstCheckpoint::from_json_bytes(&bytes)
        .map_err(|error| format!("cannot parse OPST checkpoint {}: {error}", path.display()))
}

fn checkpoint_bytes(checkpoint: &OpstCheckpoint) -> Result<Vec<u8>, String> {
    checkpoint.to_json_bytes()
}

pub fn run_cli(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("--help" | "-h" | "help") | None => {
            println!(
                "Usage: agent-canon opst train --input REQUEST.json --checkpoint-out PATH [--resume PATH] [--runtime-root PATH]"
            );
            0
        }
        Some("train") => run_train_cli(&args[1..]),
        Some(command) => {
            eprintln!("unknown opst operation: {command}");
            2
        }
    }
}

#[derive(Deserialize)]
struct TrainRequest {
    schema_version: u32,
    curriculum_digest: String,
    vocabulary: Vec<String>,
    seed: u64,
    objective: TrainingObjective,
    config: OpstTrainingConfig,
    steps_per_round: usize,
    rounds: Vec<CurriculumReport>,
}

fn run_train_cli(args: &[String]) -> i32 {
    let mut input = None;
    let mut checkpoint_out = None;
    let mut resume = None;
    let mut runtime_root = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--input" => {
                if index + 1 >= args.len() {
                    eprintln!("missing value for --input");
                    return 2;
                }
                index += 1;
                input = Some(args[index].clone());
            }
            "--checkpoint-out" => {
                if index + 1 >= args.len() {
                    eprintln!("missing value for --checkpoint-out");
                    return 2;
                }
                index += 1;
                checkpoint_out = Some(args[index].clone());
            }
            "--resume" => {
                if index + 1 >= args.len() {
                    eprintln!("missing value for --resume");
                    return 2;
                }
                index += 1;
                resume = Some(args[index].clone());
            }
            "--runtime-root" => {
                if index + 1 >= args.len() {
                    eprintln!("missing value for --runtime-root");
                    return 2;
                }
                index += 1;
                runtime_root = Some(args[index].clone());
            }
            "-h" | "--help" => {
                println!("Usage: agent-canon opst train --input REQUEST.json --checkpoint-out PATH [--resume PATH] [--runtime-root PATH]");
                return 0;
            }
            option => {
                eprintln!("unknown opst train option: {option}");
                return 2;
            }
        }
        index += 1;
    }
    let (Some(input), Some(checkpoint_out)) = (input, checkpoint_out) else {
        eprintln!("--input and --checkpoint-out are required");
        return 2;
    };
    let request: TrainRequest = match read_json_file(Path::new(&input)) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    if request.schema_version != 1 {
        eprintln!(
            "unsupported OPST training request schema version: {}",
            request.schema_version
        );
        return 2;
    }
    if request.rounds.is_empty() || request.steps_per_round == 0 {
        eprintln!("training request needs at least one round and one step per round");
        return 2;
    }
    if request.rounds.len() > MAX_CPU_ROUNDS_PER_REQUEST
        || request.steps_per_round > MAX_CPU_STEPS_PER_ROUND
    {
        eprintln!("training request exceeds the bounded CPU fixture limits");
        return 2;
    }
    let source_root = match current_source_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("{error}");
            return 2;
        }
    };
    let boundary = match crate::runtime_boundary::RuntimeArtifactBoundary::for_source(
        &source_root,
        runtime_root.as_deref().map(Path::new),
        true,
    ) {
        Ok(boundary) => boundary,
        Err(error) => {
            eprintln!("OPST checkpoint runtime boundary rejected: {error}");
            return 2;
        }
    };
    if Path::new(&checkpoint_out).is_absolute() {
        eprintln!("--checkpoint-out must be relative to the explicit runtime root");
        return 2;
    }
    let checkpoint_path = match boundary.resolve(Path::new(&checkpoint_out)) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("OPST checkpoint path rejected: {error}");
            return 2;
        }
    };
    match boundary.read_bytes(Path::new(&checkpoint_out)) {
        Ok(Some(_)) => {
            eprintln!("OPST checkpoint path already exists; choose a new checkpoint path");
            return 2;
        }
        Ok(None) => {}
        Err(error) => {
            eprintln!("cannot inspect OPST checkpoint path: {error}");
            return 2;
        }
    }
    let mut trainer = if let Some(path) = resume {
        if Path::new(&path).is_absolute() {
            eprintln!("--resume must be relative to the explicit runtime root");
            return 2;
        }
        let resume_path = match boundary.resolve(Path::new(&path)) {
            Ok(path) => path,
            Err(error) => {
                eprintln!("OPST resume path rejected: {error}");
                return 1;
            }
        };
        let checkpoint = match load_checkpoint(&resume_path) {
            Ok(checkpoint) => checkpoint,
            Err(error) => {
                eprintln!("{error}");
                return 1;
            }
        };
        match OpstTrainer::resume(checkpoint, &request.curriculum_digest, &request.config) {
            Ok(trainer) if trainer.student.vocabulary == request.vocabulary => trainer,
            Ok(_) => {
                eprintln!("checkpoint vocabulary does not match training request");
                return 2;
            }
            Err(error) => {
                eprintln!("{error}");
                return 2;
            }
        }
    } else {
        match OpstTrainer::new(
            request.vocabulary.clone(),
            request.seed,
            request.curriculum_digest.clone(),
            request.config.clone(),
        ) {
            Ok(trainer) => trainer,
            Err(error) => {
                eprintln!("{error}");
                return 2;
            }
        }
    };
    let mut reports = Vec::with_capacity(request.rounds.len());
    for round in &request.rounds {
        match trainer.train_curriculum_round(request.objective, round, request.steps_per_round) {
            Ok(report) => reports.push(report),
            Err(error) => {
                eprintln!("{error}");
                return 1;
            }
        }
    }
    let checkpoint = match checkpoint_bytes(&trainer.checkpoint()) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("{error}");
            return 1;
        }
    };
    if let Err(error) = boundary.write_once_bytes(Path::new(&checkpoint_out), &checkpoint) {
        eprintln!("{error}");
        return 1;
    }
    if let Err(error) = serde_json::to_writer_pretty(
        std::io::stdout().lock(),
        &serde_json::json!({
            "schema_version": 1,
            "reports": reports,
            "checkpoint": checkpoint_path,
            "completed_rounds": trainer.completed_rounds,
            "completed_steps": trainer.completed_steps,
            "evaluation_target": "ema_teacher"
        }),
    ) {
        eprintln!("cannot write OPST training report: {error}");
        return 1;
    }
    println!();
    0
}

fn read_json_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, String> {
    let file = std::fs::File::open(path)
        .map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let mut bytes = Vec::new();
    let mut limited = file.take((MAX_OPST_JSON_BYTES + 1) as u64);
    limited
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    if bytes.len() > MAX_OPST_JSON_BYTES {
        return Err(format!(
            "OPST input exceeds the {} byte limit: {}",
            MAX_OPST_JSON_BYTES,
            path.display()
        ));
    }
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))
}

fn current_source_root() -> Result<std::path::PathBuf, String> {
    let current_dir = env::current_dir().map_err(|error| {
        format!("AgentCanon source root unavailable: current directory: {error}")
    })?;
    let mut environment = BTreeMap::new();
    for name in [
        crate::agent_canon_source_root::SOURCE_ROOT_OVERRIDE_ENV,
        crate::agent_canon_source_root::CANON_ROOT_OVERRIDE_ENV,
    ] {
        if let Some(value) = env::var_os(name) {
            let value = value.into_string().map_err(|_| {
                format!("AgentCanon source root unavailable: {name} is not valid Unicode")
            })?;
            environment.insert(name.to_owned(), value);
        }
    }
    crate::agent_canon_source_root::resolve_source_roots(&current_dir, &environment)
        .map(|roots| roots.source_root)
        .map_err(|failure| {
            format!(
                "AgentCanon source root unavailable: {}: {}",
                failure.code, failure.detail
            )
        })
}

#[cfg(test)]
mod tests {
    use super::skew_js_from_logits;

    #[test]
    fn skew_js_is_zero_with_zero_student_gradient_for_equal_distributions() {
        let (loss, gradient) = skew_js_from_logits(&[2.0, -1.0], &[2.0, -1.0], 0.8).unwrap();

        assert!(loss.abs() < 1e-15);
        assert!(gradient.iter().all(|value| value.abs() < 1e-15));
    }

    #[test]
    fn skew_js_gradient_matches_hand_derived_two_token_case() {
        // p=(1/2,1/2), q=(3/4,1/4), alpha=1/2, and m=(5/8,3/8).
        // The softmax-logit gradient is (ln((4/5)/(4/3))/8, its negative).
        let q_logits = [3.0_f64.ln(), 1.0_f64.ln()];
        let (loss, gradient) = skew_js_from_logits(&[0.0, 0.0], &q_logits, 0.5).unwrap();
        let expected_loss = 0.375 * (6.0_f64 / 5.0).ln()
            + 0.125 * (2.0_f64 / 3.0).ln()
            + 0.25 * (4.0_f64 / 5.0).ln()
            + 0.25 * (4.0_f64 / 3.0).ln();
        let expected_first_gradient = ((4.0_f64 / 5.0) / (4.0_f64 / 3.0)).ln() / 8.0;

        assert!((loss - expected_loss).abs() < 1e-12);
        assert!((gradient[0] - expected_first_gradient).abs() < 1e-12);
        assert!((gradient[1] + expected_first_gradient).abs() < 1e-12);
    }
}
