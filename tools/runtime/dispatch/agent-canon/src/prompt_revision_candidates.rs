// @dependency-start
// contract implementation
// responsibility Analyzes one explicitly selected completed public or synthetic run observation as a read-only input to the existing improvement guide.
// upstream implementation ../agent_runtime_dashboard.rs owns opt-in artifact selection and current-guide evidence
// upstream design ../../../../../agents/skills/empirical-prompt-tuning.md owns candidate evaluation and adoption
// downstream implementation ./agent_runtime_dashboard.rs renders the selected observation in the existing improvement guide
// @dependency-end
//! Analyze one selected, completed public or synthetic run observation.
//!
//! The `--observation` artifact stores fingerprints and evidence locators rather
//! than prompt or tool-output text. The default guide route never invokes this
//! analyzer; a selected file is read only from the external runtime boundary.

use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub const MAX_OBSERVATION_BYTES: usize = 1_048_576;
const OBSERVATION_SCHEMA: &str = "agent-canon.completed-run-observation.v1";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum SourceClass {
    Public,
    Synthetic,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum RunOutcome {
    Success,
    Failure,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum StepKind {
    Investigation,
    ToolAttempt,
    EnvironmentCheck,
    Recovery,
    PromptGap,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum StepStatus {
    Success,
    Failed,
    Observed,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum FailureClass {
    Tool,
    Environment,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum CauseCategory {
    PromptGap,
    ToolFailure,
    EnvironmentFailure,
    Unknown,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    schema: String,
    source_class: SourceClass,
    source_locator: String,
    completed: bool,
    run_id: String,
    run_outcome: RunOutcome,
    #[serde(default)]
    instruction_owner: Option<String>,
    #[serde(default)]
    instruction_revision: Option<String>,
    #[serde(default)]
    metrics: Option<ObservationMetrics>,
    steps: Vec<ObservationStep>,
    #[serde(default)]
    selected_review: Option<SelectedReview>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservationMetrics {
    #[serde(default)]
    latency_ms: Option<u64>,
    #[serde(default)]
    retry_count: Option<u64>,
    #[serde(default)]
    tool_call_count: Option<u64>,
    #[serde(default)]
    total_tokens: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservationStep {
    step_id: String,
    kind: StepKind,
    status: StepStatus,
    evidence_locator: String,
    #[serde(default)]
    query_fingerprint: Option<String>,
    #[serde(default)]
    result_fingerprint: Option<String>,
    #[serde(default)]
    tool: Option<String>,
    #[serde(default)]
    failure_class: Option<FailureClass>,
    #[serde(default)]
    failure_code: Option<String>,
    #[serde(default)]
    recovery_of_step_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SelectedReview {
    selected: bool,
    cause_category: CauseCategory,
    #[serde(default)]
    specific_reason: Option<String>,
    #[serde(default)]
    evidence_locator: Option<String>,
    #[serde(default)]
    supporting_step_ids: Vec<String>,
    #[serde(default)]
    nearby_cases: Vec<String>,
}

#[derive(Clone, Debug)]
struct SupportedCause<'a> {
    category: CauseCategory,
    reason: &'a str,
    evidence_locator: &'a str,
    supporting_step_ids: Vec<&'a str>,
    nearby_cases: Vec<&'a str>,
}

/// Render one opt-in observation and its comparison with the current guide inputs.
pub(crate) fn render_selected_observation(
    value: &Value,
    guide_records: &[(PathBuf, Value)],
    known_skills: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let observation: Observation = serde_json::from_value(value.clone())
        .map_err(|error| format!("selected observation schema is invalid: {error}"))?;
    validate_observation(&observation)?;

    let steps = observation
        .steps
        .iter()
        .map(|step| (step.step_id.as_str(), step))
        .collect::<BTreeMap<_, _>>();
    let cause = supported_cause(&observation, &steps);
    let mut lines = vec![
        "This section analyzes only the explicitly selected completed public or synthetic artifact. It does not read transcripts, tool-output text, or other sessions, and it does not apply a change.".to_owned(),
        format!(
            "- class: `{}`; source: `{}`; run: `{}`; outcome: `{}`; completed: `yes`.",
            source_class_name(observation.source_class),
            observation.source_locator,
            observation.run_id,
            outcome_name(observation.run_outcome),
        ),
        format!(
            "- instruction owner: `{}`; supplied revision: `{}`.",
            observation
                .instruction_owner
                .as_deref()
                .unwrap_or("unknown"),
            observation
                .instruction_revision
                .as_deref()
                .unwrap_or("unknown"),
        ),
        format!(
            "- recorded metrics: latency_ms=`{}`, retry_count=`{}`, tool_call_count=`{}`, total_tokens=`{}`; omitted values remain `unknown`.",
            observation.metrics.as_ref().and_then(|metrics| metrics.latency_ms).map_or_else(|| "unknown".to_owned(), |value| value.to_string()),
            observation.metrics.as_ref().and_then(|metrics| metrics.retry_count).map_or_else(|| "unknown".to_owned(), |value| value.to_string()),
            observation.metrics.as_ref().and_then(|metrics| metrics.tool_call_count).map_or_else(|| "unknown".to_owned(), |value| value.to_string()),
            observation.metrics.as_ref().and_then(|metrics| metrics.total_tokens).map_or_else(|| "unknown".to_owned(), |value| value.to_string()),
        ),
        String::new(),
        "### Observed investigation and recovery".to_owned(),
        String::new(),
    ];
    append_investigation_observations(&observation, &mut lines);
    append_failure_observations(&observation, &mut lines);
    append_recovery_observations(&observation, &steps, &mut lines);

    lines.push(String::new());
    lines.push("### Selected cause assessment".to_owned());
    lines.push(String::new());
    if let Some(cause) = &cause {
        lines.push(format!(
            "- supported category: `{}`; reason: {}",
            cause_name(cause.category),
            escape_markdown(cause.reason),
        ));
        lines.push(format!(
            "  - selected review evidence: `{}`; supporting steps: `{}`.",
            cause.evidence_locator,
            cause.supporting_step_ids.join("`, `"),
        ));
    } else {
        lines.push(
            "- `unknown`: no selected review with a specific reason and matching evidence supports a cause. Keep the observation for investigation; do not convert it into a prompt defect.".to_owned(),
        );
    }

    lines.push(String::new());
    lines.push("### Prompt revision review input".to_owned());
    lines.push(String::new());
    if cause
        .as_ref()
        .is_some_and(|cause| cause.category == CauseCategory::PromptGap)
    {
        let owner = observation.instruction_owner.as_deref();
        let revision = observation.instruction_revision.as_deref();
        let nearby_cases = cause.as_ref().map(|cause| &cause.nearby_cases);
        match (owner, revision, nearby_cases) {
            (Some(owner), Some(revision), Some(nearby_cases))
                if known_skills.contains(owner)
                    && revision != "unknown"
                    && !nearby_cases.is_empty()
                    && nearby_cases.iter().all(|case| safe_nearby_case(case)) =>
            {
                lines.push(format!(
                    "- review input for `skill:{owner}` at supplied revision `{revision}`; reason: {}",
                    escape_markdown(cause.as_ref().unwrap().reason),
                ));
                lines.push(format!(
                    "  - selected source: `{}`; run: `{}`; review evidence: `{}`; status: `not_applied`.",
                    observation.source_locator,
                    observation.run_id,
                    cause.as_ref().unwrap().evidence_locator,
                ));
                lines.push(format!(
                    "  - recheck nearby cases: {}",
                    nearby_cases
                        .iter()
                        .map(|case| escape_markdown(case))
                        .collect::<Vec<_>>()
                        .join("; "),
                ));
            }
            _ => lines.push(
                "- cause is supported as a prompt gap, but owner, supplied instruction revision, or nearby cases are incomplete; candidate input status is `unknown` and nothing is proposed.".to_owned(),
            ),
        }
    } else {
        lines.push(
            "- none: the selected review does not support a prompt gap. Tool failures, environment failures, repeated investigation, and recovery remain observations unless the selected review supports a separate prompt cause.".to_owned(),
        );
    }

    lines.push(String::new());
    lines.push("### Comparison with current guide evidence".to_owned());
    lines.push(String::new());
    append_guide_comparison(&observation, guide_records, &mut lines);
    Ok(lines)
}

fn validate_observation(observation: &Observation) -> Result<(), String> {
    if observation.schema != OBSERVATION_SCHEMA {
        return Err(format!(
            "unsupported observation schema: {}",
            observation.schema
        ));
    }
    if !observation.completed {
        return Err("selected observation must describe a completed run".to_owned());
    }
    if !safe_token(&observation.run_id) {
        return Err("selected observation run_id is invalid".to_owned());
    }
    if !valid_source_locator(observation.source_class, &observation.source_locator) {
        return Err(
            "selected observation source locator does not match its public/synthetic class"
                .to_owned(),
        );
    }
    if observation.steps.is_empty() || observation.steps.len() > 200 {
        return Err("selected observation must contain between 1 and 200 steps".to_owned());
    }
    if let Some(owner) = &observation.instruction_owner {
        if !safe_token(owner) {
            return Err("selected observation instruction_owner is invalid".to_owned());
        }
    }
    if let Some(revision) = &observation.instruction_revision {
        if !safe_token(revision) {
            return Err("selected observation instruction_revision is invalid".to_owned());
        }
    }

    let mut step_ids = BTreeSet::new();
    for step in &observation.steps {
        if !safe_token(&step.step_id) || !step_ids.insert(step.step_id.as_str()) {
            return Err("selected observation step IDs must be unique safe identifiers".to_owned());
        }
        if !valid_source_locator(observation.source_class, &step.evidence_locator) {
            return Err(format!(
                "step {} has an invalid evidence locator",
                step.step_id
            ));
        }
        if let Some(fingerprint) = step.query_fingerprint.as_deref() {
            if !valid_fingerprint(fingerprint) {
                return Err(format!(
                    "step {} has an invalid query fingerprint",
                    step.step_id
                ));
            }
        }
        if let Some(fingerprint) = step.result_fingerprint.as_deref() {
            if !valid_fingerprint(fingerprint) {
                return Err(format!(
                    "step {} has an invalid result fingerprint",
                    step.step_id
                ));
            }
        }
        if let Some(tool) = step.tool.as_deref() {
            if !safe_token(tool) {
                return Err(format!(
                    "step {} has an invalid tool identifier",
                    step.step_id
                ));
            }
        }
        if let Some(code) = step.failure_code.as_deref() {
            if !safe_token(code) {
                return Err(format!("step {} has an invalid failure code", step.step_id));
            }
        }
        if step.kind == StepKind::Recovery
            && (step.recovery_of_step_ids.is_empty()
                || step.recovery_of_step_ids.len() > observation.steps.len()
                || step.recovery_of_step_ids.iter().any(|id| !safe_token(id)))
        {
            return Err(format!(
                "recovery step {} has invalid references",
                step.step_id
            ));
        }
    }
    if let Some(review) = &observation.selected_review {
        if review.supporting_step_ids.len() > observation.steps.len()
            || review.nearby_cases.len() > 10
        {
            return Err(
                "selected review has too many evidence or nearby-case references".to_owned(),
            );
        }
    }
    for step in &observation.steps {
        for referenced in &step.recovery_of_step_ids {
            if !step_ids.contains(referenced.as_str()) {
                return Err(format!(
                    "recovery step {} references missing step {}",
                    step.step_id, referenced
                ));
            }
        }
    }
    Ok(())
}

fn append_investigation_observations(observation: &Observation, lines: &mut Vec<String>) {
    let mut groups = BTreeMap::<&str, Vec<&ObservationStep>>::new();
    let mut incomparable = 0usize;
    for step in &observation.steps {
        if step.kind != StepKind::Investigation || step.status != StepStatus::Success {
            continue;
        }
        let Some(query) = step.query_fingerprint.as_deref() else {
            incomparable += 1;
            continue;
        };
        groups.entry(query).or_default().push(step);
    }
    let repeats = groups
        .into_iter()
        .filter(|(_, steps)| steps.len() > 1)
        .collect::<Vec<_>>();
    let has_repeats = !repeats.is_empty();
    let successful_investigation_count = observation
        .steps
        .iter()
        .filter(|step| step.kind == StepKind::Investigation && step.status == StepStatus::Success)
        .count();
    if repeats.is_empty() && successful_investigation_count == 0 {
        lines.push(
            "- no successful investigation step was supplied; repetition status is `unknown`."
                .to_owned(),
        );
    } else if repeats.is_empty() && incomparable == 0 {
        lines.push(
            format!(
                "- no repeated query fingerprint was found among `{successful_investigation_count}` successful investigation step(s)."
            ),
        );
    } else if repeats.is_empty() {
        lines.push(
            format!(
                "- no repeated query fingerprint was found among comparable investigation steps; `{incomparable}` step(s) have an unknown repetition status because their query fingerprints are missing."
            ),
        );
    }
    for (query, steps) in repeats {
        let result_fingerprints = steps
            .iter()
            .filter_map(|step| step.result_fingerprint.as_deref())
            .collect::<BTreeSet<_>>();
        let result_state = if steps.iter().all(|step| step.result_fingerprint.is_some())
            && result_fingerprints.len() == 1
        {
            "same recorded result fingerprint"
        } else if result_fingerprints.len() > 1 {
            "different recorded result fingerprints"
        } else {
            "result fingerprint unknown"
        };
        lines.push(format!(
            "- query fingerprint `{}` repeated in {} successful investigation steps; {}. This records repetition, not whether it was unnecessary.",
            query,
            steps.len(),
            result_state,
        ));
        lines.push(format!(
            "  - steps: `{}`; evidence: {}.",
            steps
                .iter()
                .map(|step| step.step_id.as_str())
                .collect::<Vec<_>>()
                .join("`, `"),
            steps
                .iter()
                .map(|step| format!("`{}`", step.evidence_locator))
                .collect::<Vec<_>>()
                .join(", "),
        ));
    }
    if incomparable > 0 && has_repeats {
        lines.push(format!(
            "- `{incomparable}` successful investigation step(s) lack a query fingerprint; repetition status is `unknown` for those steps."
        ));
    }
}

fn append_failure_observations(observation: &Observation, lines: &mut Vec<String>) {
    let failures = observation
        .steps
        .iter()
        .filter(|step| {
            matches!(
                step.kind,
                StepKind::ToolAttempt | StepKind::EnvironmentCheck
            ) && step.status == StepStatus::Failed
        })
        .collect::<Vec<_>>();
    if failures.is_empty() {
        lines.push("- no failed tool attempt or environment check was recorded.".to_owned());
        return;
    }
    for step in failures {
        let class = match (step.kind, step.failure_class) {
            (StepKind::EnvironmentCheck, _) | (_, Some(FailureClass::Environment)) => {
                "environment failure observed"
            }
            (StepKind::ToolAttempt, Some(FailureClass::Tool)) => "tool failure observed",
            _ => "failure observed; class unknown",
        };
        lines.push(format!(
            "- `{}`: {}; code `{}`; evidence `{}`.",
            step.step_id,
            class,
            step.failure_code.as_deref().unwrap_or("unknown"),
            step.evidence_locator,
        ));
    }
}

fn append_recovery_observations(
    observation: &Observation,
    steps: &BTreeMap<&str, &ObservationStep>,
    lines: &mut Vec<String>,
) {
    let recoveries = observation
        .steps
        .iter()
        .filter(|step| step.kind == StepKind::Recovery && step.status == StepStatus::Success)
        .collect::<Vec<_>>();
    if recoveries.is_empty() {
        lines.push("- no successful recovery step was recorded.".to_owned());
        return;
    }
    for recovery in recoveries {
        let recovered = recovery
            .recovery_of_step_ids
            .iter()
            .filter(|id| {
                steps.get(id.as_str()).is_some_and(|step| {
                    matches!(
                        step.kind,
                        StepKind::ToolAttempt | StepKind::EnvironmentCheck
                    ) && step.status == StepStatus::Failed
                })
            })
            .cloned()
            .collect::<Vec<_>>();
        if recovered.is_empty() {
            lines.push(format!(
                "- recovery step `{}` succeeded but did not reference a recorded failed tool/environment step; recovery target is `unknown`.",
                recovery.step_id
            ));
        } else {
            lines.push(format!(
                "- recovery step `{}` succeeded for failed step(s) `{}`; evidence `{}`; final run outcome `{}`.",
                recovery.step_id,
                recovered.join("`, `"),
                recovery.evidence_locator,
                outcome_name(observation.run_outcome),
            ));
        }
    }
}

fn supported_cause<'a>(
    observation: &'a Observation,
    steps: &BTreeMap<&str, &'a ObservationStep>,
) -> Option<SupportedCause<'a>> {
    let review = observation.selected_review.as_ref()?;
    if !review.selected {
        return None;
    }
    let reason = review.specific_reason.as_deref()?;
    if !specific_reason(reason) {
        return None;
    }
    let evidence_locator = review.evidence_locator.as_deref()?;
    if !valid_source_locator(observation.source_class, evidence_locator)
        || review.supporting_step_ids.is_empty()
    {
        return None;
    }
    let supporting = review
        .supporting_step_ids
        .iter()
        .map(|id| steps.get(id.as_str()).copied())
        .collect::<Option<Vec<_>>>()?;
    let supports_category = match review.cause_category {
        CauseCategory::PromptGap => supporting
            .iter()
            .any(|step| step.kind == StepKind::PromptGap && step.status == StepStatus::Observed),
        CauseCategory::ToolFailure => supporting.iter().any(|step| {
            step.kind == StepKind::ToolAttempt
                && step.status == StepStatus::Failed
                && step.failure_class == Some(FailureClass::Tool)
        }),
        CauseCategory::EnvironmentFailure => supporting.iter().any(|step| {
            (step.kind == StepKind::EnvironmentCheck && step.status == StepStatus::Failed)
                || (step.kind == StepKind::ToolAttempt
                    && step.status == StepStatus::Failed
                    && step.failure_class == Some(FailureClass::Environment))
        }),
        CauseCategory::Unknown => false,
    };
    supports_category.then(|| SupportedCause {
        category: review.cause_category,
        reason,
        evidence_locator,
        supporting_step_ids: review
            .supporting_step_ids
            .iter()
            .map(String::as_str)
            .collect(),
        nearby_cases: review.nearby_cases.iter().map(String::as_str).collect(),
    })
}

fn append_guide_comparison(
    observation: &Observation,
    guide_records: &[(PathBuf, Value)],
    lines: &mut Vec<String>,
) {
    if guide_records.is_empty() {
        lines.push(
            "- current guide comparison is `unknown`: no hook records were available to this invocation. This may mean no archive was mounted or no rows were found; run/step matches and prompt-repair counts are not inferred as zero.".to_owned(),
        );
        lines.push(format!(
            "- selected artifact source: `{}`; the current guide remains a separate aggregate.",
            observation.source_locator,
        ));
        return;
    }
    let records_with_run_identity = guide_records
        .iter()
        .filter(|(_, entry)| {
            !text(entry, "codex_trace_key").is_empty() || !text(entry, "codex_thread_id").is_empty()
        })
        .collect::<Vec<_>>();
    let run_records = records_with_run_identity
        .iter()
        .filter(|(_, entry)| {
            text(entry, "codex_trace_key") == observation.run_id
                || text(entry, "codex_thread_id") == observation.run_id
        })
        .collect::<Vec<_>>();
    let records_with_step_identity = guide_records
        .iter()
        .filter(|(_, entry)| {
            ["hook_invocation_id", "event_id", "hook_run_id"]
                .iter()
                .any(|field| !text(entry, field).is_empty())
        })
        .collect::<Vec<_>>();
    let matching_steps = observation
        .steps
        .iter()
        .filter(|step| {
            records_with_step_identity.iter().any(|(_, entry)| {
                ["hook_invocation_id", "event_id", "hook_run_id"]
                    .iter()
                    .any(|field| text(entry, field) == step.step_id)
            })
        })
        .map(|step| step.step_id.as_str())
        .collect::<Vec<_>>();
    let feedback_records = guide_records
        .iter()
        .filter(|(_, entry)| {
            entry
                .get("feedback_action")
                .and_then(Value::as_str)
                .is_some()
                && matches!(
                    entry.get("feedback_targets"),
                    Some(Value::String(_)) | Some(Value::Array(_))
                )
        })
        .collect::<Vec<_>>();
    let prompt_repair_records = observation.instruction_owner.as_deref().and_then(|owner| {
        if feedback_records.is_empty() {
            return None;
        }
        Some(
            feedback_records
                .iter()
                .filter(|(_, entry)| {
                    text(entry, "feedback_action") == "prompt_repair"
                        && string_values(entry.get("feedback_targets"))
                            .iter()
                            .any(|target| target == &format!("skill:{owner}"))
                })
                .count(),
        )
    });
    let run_match_count = (!records_with_run_identity.is_empty()).then_some(run_records.len());
    let step_match_count = (!records_with_step_identity.is_empty()).then_some(matching_steps.len());
    lines.push(format!(
        "- current guide scan: `{}` hook record(s); run identity present in `{}`; selected run ID matches `{}` record(s); step identity present in `{}`; exact step IDs match `{}` of `{}` selected step(s); feedback fields present in `{}`; prompt-repair records for the target owner among those fields: `{}`.",
        guide_records.len(),
        records_with_run_identity.len(),
        run_match_count.map_or_else(|| "unknown".to_owned(), |count| count.to_string()),
        records_with_step_identity.len(),
        step_match_count.map_or_else(|| "unknown".to_owned(), |count| count.to_string()),
        observation.steps.len(),
        feedback_records.len(),
        prompt_repair_records.map_or_else(|| "unknown".to_owned(), |count| count.to_string()),
    ));
    if records_with_run_identity.len() < guide_records.len()
        || records_with_step_identity.len() < guide_records.len()
        || feedback_records.len() < guide_records.len()
    {
        lines.push(
            "  - missing run, step, or feedback fields remain unknown; the comparison is limited to fields present in the current guide scan.".to_owned(),
        );
    }
    if run_records.is_empty() || matching_steps.len() < observation.steps.len() {
        lines.push(
            "  - unmatched run/step evidence is not present in this guide scan; this does not establish absence from other public/synthetic artifacts or archives.".to_owned(),
        );
    }
    lines.push(format!(
        "- selected artifact source: `{}`; current guide remains a separate aggregate and does not contain the selected step results unless an exact identity match is shown above.",
        observation.source_locator,
    ));
}

fn valid_source_locator(source_class: SourceClass, value: &str) -> bool {
    if value.is_empty()
        || value.len() > 512
        || value.chars().any(|character| {
            character.is_whitespace() || character.is_control() || character == '`'
        })
    {
        return false;
    }
    match source_class {
        SourceClass::Public => value.starts_with("https://"),
        SourceClass::Synthetic => value.starts_with("synthetic://"),
    }
}

fn safe_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.:".contains(character))
}

fn valid_fingerprint(value: &str) -> bool {
    (8..=128).contains(&value.len()) && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn specific_reason(value: &str) -> bool {
    let trimmed = value.trim();
    (15..=500).contains(&trimmed.chars().count())
        && !trimmed.chars().any(char::is_control)
        && !matches!(
            trimmed.to_ascii_lowercase().as_str(),
            "unknown" | "n/a" | "none"
        )
}

fn safe_nearby_case(value: &str) -> bool {
    let trimmed = value.trim();
    (8..=240).contains(&trimmed.chars().count()) && !trimmed.chars().any(char::is_control)
}

fn escape_markdown(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(character, '\\' | '`' | '*' | '_' | '[' | ']' | '|' | '#') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

fn outcome_name(value: RunOutcome) -> &'static str {
    match value {
        RunOutcome::Success => "success",
        RunOutcome::Failure => "failure",
        RunOutcome::Unknown => "unknown",
    }
}

fn source_class_name(value: SourceClass) -> &'static str {
    match value {
        SourceClass::Public => "public",
        SourceClass::Synthetic => "synthetic",
    }
}

fn cause_name(value: CauseCategory) -> &'static str {
    match value {
        CauseCategory::PromptGap => "prompt_gap",
        CauseCategory::ToolFailure => "tool_failure",
        CauseCategory::EnvironmentFailure => "environment_failure",
        CauseCategory::Unknown => "unknown",
    }
}

fn text<'a>(entry: &'a Value, key: &str) -> &'a str {
    entry.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn string_values(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::String(value)) if !value.is_empty() => vec![value.clone()],
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SKILL: &str = "empirical-prompt-tuning";
    const REVISION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const SOURCE: &str = "synthetic://issue-1657/run-42";

    fn known_skills() -> BTreeSet<String> {
        [SKILL.to_owned()].into_iter().collect()
    }

    fn guide_records() -> Vec<(PathBuf, Value)> {
        vec![(
            PathBuf::from("hook-run.jsonl"),
            json!({
                "codex_trace_key": "run-42",
                "hook_invocation_id": "investigation-1",
                "feedback_action": "prompt_repair",
                "feedback_targets": [format!("skill:{SKILL}")]
            }),
        )]
    }

    fn base_observation() -> Value {
        json!({
            "schema": OBSERVATION_SCHEMA,
            "source_class": "synthetic",
            "source_locator": SOURCE,
            "completed": true,
            "run_id": "run-42",
            "run_outcome": "success",
            "instruction_owner": SKILL,
            "instruction_revision": REVISION,
            "steps": [
                {"step_id":"investigation-1","kind":"investigation","status":"success","evidence_locator":"synthetic://issue-1657/run-42#step=investigation-1","query_fingerprint":"1".repeat(64),"result_fingerprint":"2".repeat(64)},
                {"step_id":"investigation-2","kind":"investigation","status":"success","evidence_locator":"synthetic://issue-1657/run-42#step=investigation-2","query_fingerprint":"1".repeat(64),"result_fingerprint":"2".repeat(64)},
                {"step_id":"tool-1","kind":"tool_attempt","status":"failed","evidence_locator":"synthetic://issue-1657/run-42#step=tool-1","tool":"Search","failure_class":"tool","failure_code":"invalid_argument"},
                {"step_id":"recovery-1","kind":"recovery","status":"success","evidence_locator":"synthetic://issue-1657/run-42#step=recovery-1","recovery_of_step_ids":["tool-1"]}
            ],
            "selected_review": {
                "selected":true,
                "cause_category":"tool_failure",
                "specific_reason":"The tool rejected an unsupported option, then a corrected call succeeded.",
                "evidence_locator":"synthetic://issue-1657/run-42#review=1",
                "supporting_step_ids":["tool-1","recovery-1"],
                "nearby_cases":["A missing executable should remain an environment failure."]
            }
        })
    }

    #[test]
    fn repeated_successful_investigation_and_recovery_remain_observations() {
        let lines =
            render_selected_observation(&base_observation(), &guide_records(), &known_skills())
                .unwrap()
                .join("\n");

        assert!(lines.contains("same recorded result fingerprint"));
        assert!(lines.contains("recovery step `recovery-1` succeeded"));
        assert!(lines.contains("supported category: `tool_failure`"));
        assert!(lines.contains("The tool rejected an unsupported option"));
        assert!(lines.contains("latency_ms=`unknown`, retry_count=`unknown`"));
        assert!(!lines.contains("review input for `skill:empirical-prompt-tuning`"));
        assert!(
            lines.contains("prompt-repair records for the target owner among those fields: `1`")
        );
        assert!(lines.contains("selected run ID matches `1` record(s)"));
        assert!(lines.contains("exact step IDs match `1` of `4` selected step(s)"));
    }

    #[test]
    fn environment_failure_requires_environment_evidence_and_does_not_become_a_prompt_candidate() {
        let mut observation = base_observation();
        observation["steps"].as_array_mut().unwrap().push(json!({
            "step_id":"network-check",
            "kind":"environment_check",
            "status":"failed",
            "evidence_locator":"synthetic://issue-1657/run-42#step=network-check",
            "failure_code":"network_unavailable"
        }));
        observation["selected_review"] = json!({
            "selected":true,
            "cause_category":"environment_failure",
            "specific_reason":"The network check failed before the provider request could complete.",
            "evidence_locator":"synthetic://issue-1657/run-42#review=environment",
            "supporting_step_ids":["network-check"],
            "nearby_cases":["A provider validation rejection is a tool result, not a network outage."]
        });
        let lines = render_selected_observation(&observation, &[], &known_skills())
            .unwrap()
            .join("\n");

        assert!(lines.contains("environment failure observed"));
        assert!(lines.contains("supported category: `environment_failure`"));
        assert!(lines.contains("none: the selected review does not support a prompt gap"));
        assert!(!lines.contains("review input for `skill:"));
    }

    #[test]
    fn supported_prompt_gap_needs_selected_reason_revision_and_nearby_cases() {
        let mut observation = base_observation();
        observation["steps"].as_array_mut().unwrap().push(json!({
            "step_id":"gap-1",
            "kind":"prompt_gap",
            "status":"observed",
            "evidence_locator":"synthetic://issue-1657/run-42#step=gap-1"
        }));
        observation["selected_review"] = json!({
            "selected":true,
            "cause_category":"prompt_gap",
            "specific_reason":"The selected instruction omits the provider's required regional field.",
            "evidence_locator":"synthetic://issue-1657/run-42#review=prompt-gap",
            "supporting_step_ids":["gap-1"],
            "nearby_cases":["A provider with an optional region must not receive a required-field rule."]
        });
        observation["metrics"] = json!({
            "latency_ms": 4200,
            "retry_count": 1,
            "tool_call_count": 5,
            "total_tokens": 980
        });
        let lines = render_selected_observation(&observation, &[], &known_skills())
            .unwrap()
            .join("\n");

        assert!(lines.contains("supported category: `prompt_gap`"));
        assert!(lines.contains("review input for `skill:empirical-prompt-tuning`"));
        assert!(lines.contains(&format!("revision `{REVISION}`")));
        assert!(lines.contains("not_applied"));
        assert!(lines.contains("nearby cases"));
        assert!(lines.contains(
            "latency_ms=`4200`, retry_count=`1`, tool_call_count=`5`, total_tokens=`980`"
        ));
    }

    #[test]
    fn missing_revision_or_unselected_review_stays_unknown() {
        let mut observation = base_observation();
        observation["instruction_revision"] = Value::Null;
        observation["selected_review"]["selected"] = json!(false);
        let lines = render_selected_observation(&observation, &[], &known_skills())
            .unwrap()
            .join("\n");

        assert!(lines.contains("supplied revision: `unknown`"));
        assert!(lines.contains("`unknown`: no selected review"));
        assert!(!lines.contains("review input for `skill:"));
    }

    #[test]
    fn selected_artifact_rejects_transcript_or_other_unlisted_raw_fields() {
        let mut observation = base_observation();
        observation["transcript"] = json!("private raw trace");

        assert!(render_selected_observation(&observation, &[], &known_skills()).is_err());
    }

    #[test]
    fn incomplete_selected_cause_is_not_supported() {
        let mut observation = base_observation();
        observation["selected_review"]["cause_category"] = json!("tool_failure");
        observation["selected_review"]["supporting_step_ids"] = json!(["investigation-1"]);
        let lines = render_selected_observation(&observation, &[], &known_skills())
            .unwrap()
            .join("\n");

        assert!(lines.contains("`unknown`: no selected review"));
        assert!(lines.contains("none: the selected review does not support a prompt gap"));
    }

    #[test]
    fn missing_current_guide_records_remain_unknown_in_the_comparison() {
        let lines = render_selected_observation(&base_observation(), &[], &known_skills())
            .unwrap()
            .join("\n");

        assert!(lines.contains("current guide comparison is `unknown`"));
        assert!(!lines.contains("selected run ID matches `0`"));
        assert!(lines.contains("not inferred as zero"));
    }
}
