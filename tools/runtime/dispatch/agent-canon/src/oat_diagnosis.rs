// @dependency-start
// contract implementation
// responsibility Runs explicit, offline OAT step diagnosis over caller-selected observable traces.
// upstream design ../../../../../documents/runtime/runtime-log-archive.md keeps runtime evidence outside source trees
// upstream design ../../../../../eval/definitions/eval_result_families.toml owns the selected OAT result family
// upstream implementation eval_archive_paths.rs resolves the runtime-local result family directory
// upstream implementation runtime_boundary.rs owns external artifact containment and atomic append
// upstream implementation ../../../python-provider/src/oat_runtime.rs calls the pinned third-party OAT implementation
// downstream implementation main.rs exposes the opt-in oat-step-diagnosis command
// downstream implementation agent_runtime_dashboard.rs reads the bounded diagnostic artifacts
// @dependency-end

//! Optional, offline step diagnosis through the pinned OAT Python provider.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const UPSTREAM_REVISION: &str = "7aeefc14c7eacb53560b154fbf7e7ac112e980d2";
pub const REQUEST_SCHEMA: &str = "agent_canon.oat_request.v1";
pub const RESPONSE_SCHEMA: &str = "agent_canon.oat_provider_response.v1";
pub const ARTIFACT_SCHEMA: &str = "agent_canon.oat_diagnosis.v1";
const DEFAULT_OUTPUT: &str = "eval-results/oat-step-diagnosis/diagnoses.jsonl";
const MAX_REQUEST_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Success,
    Failure,
    Unknown,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    FailureAttribution,
    Detection,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    schema: String,
    mode: Mode,
    corpus_revision: String,
    proxy_model_revision: String,
    tokenizer_revision: String,
    conformal_alpha: f64,
    seed: u64,
    splits: Splits,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Splits {
    train: Vec<Trace>,
    model_selection: Vec<Trace>,
    calibration: Vec<Trace>,
    targets: Vec<Trace>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    run_id: String,
    task_group_id: String,
    outcome: Outcome,
    rubric_id: String,
    outcome_locator: String,
    question: String,
    original_step_ids: Vec<String>,
    steps: Vec<TraceStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contributing_step_ids: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TraceStep {
    step_id: String,
    evidence_locator: String,
    #[serde(default)]
    tool_event: Option<ToolEvent>,
    #[serde(default)]
    assistant_output: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ToolEvent {
    #[serde(default)]
    tool_name: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    input_summary: Option<String>,
    #[serde(default)]
    output_summary: Option<String>,
    #[serde(default)]
    error_summary: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProviderResponse {
    schema: String,
    status: String,
    upstream_revision: String,
    model: ModelIdentity,
    calibration: CalibrationIdentity,
    training: TrainingStats,
    simple_representation: SimpleRepresentation,
    timing: Timing,
    targets: Vec<TargetScores>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TrainingStats {
    best_epoch: u64,
    seed: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SimpleRepresentation {
    revision: String,
    method: String,
    threshold: f64,
    fallback_min_detections: usize,
    score_normalization: String,
    targets: Vec<TargetScores>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ModelIdentity {
    revision: String,
    proxy_model_revision: String,
    tokenizer_revision: String,
    layer: i64,
    aggregation: String,
    latent_dim: usize,
    interpolation: String,
    solver: String,
    control_gate: bool,
    coral_alignment: bool,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct CalibrationIdentity {
    revision: String,
    corpus_revision: String,
    conformal_alpha: f64,
    threshold: f64,
    fallback_min_detections: usize,
    score_normalization: String,
    coverage_claim: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Timing {
    model_load_ms: f64,
    extraction_ms: f64,
    preprocessing_ms: f64,
    baseline_ms: f64,
    training_ms: f64,
    calibration_ms: f64,
    scoring_ms: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetScores {
    run_id: String,
    extraction_status: String,
    scored: Vec<ScoredStep>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScoredStep {
    step_id: String,
    score: f64,
    selected: bool,
}

#[derive(Debug)]
struct Options {
    root: PathBuf,
    runtime_root: Option<PathBuf>,
    input: PathBuf,
    oat_root: PathBuf,
    proxy_model: PathBuf,
    provider: PathBuf,
    device: String,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        root: env::current_dir().map_err(|error| error.to_string())?,
        runtime_root: None,
        input: PathBuf::new(),
        oat_root: PathBuf::new(),
        proxy_model: PathBuf::new(),
        provider: env::var_os("AGENT_CANON_PYTHON_PROVIDER")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("agent-canon-python-provider")),
        device: "cpu".into(),
    };
    let mut index = 0;
    while index < args.len() {
        let token = &args[index];
        if matches!(token.as_str(), "-h" | "--help") {
            return Err(String::new());
        }
        let (name, inline) = token
            .split_once('=')
            .map_or((token.as_str(), None), |(name, value)| (name, Some(value)));
        let value = if let Some(value) = inline {
            value.to_owned()
        } else {
            index += 1;
            args.get(index)
                .filter(|value| !value.starts_with('-'))
                .cloned()
                .ok_or_else(|| format!("argument {name}: expected one argument"))?
        };
        match name {
            "--root" => options.root = PathBuf::from(value),
            "--runtime-root" => options.runtime_root = Some(PathBuf::from(value)),
            "--input" => options.input = PathBuf::from(value),
            "--oat-root" => options.oat_root = PathBuf::from(value),
            "--proxy-model" => options.proxy_model = PathBuf::from(value),
            "--provider" => options.provider = PathBuf::from(value),
            "--device" if matches!(value.as_str(), "cpu" | "cuda") => options.device = value,
            "--device" => return Err("argument --device: choose from cpu, cuda".into()),
            _ => return Err(format!("unrecognized argument: {name}")),
        }
        index += 1;
    }
    for (name, path) in [
        ("--input", &options.input),
        ("--oat-root", &options.oat_root),
        ("--proxy-model", &options.proxy_model),
    ] {
        if path.as_os_str().is_empty() {
            return Err(format!("argument {name} is required"));
        }
    }
    Ok(options)
}

fn nonempty(value: &str, label: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        Err(format!(
            "{label} must be non-empty text without control characters"
        ))
    } else {
        Ok(())
    }
}

fn is_revision_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn has_observable_step_content(step: &TraceStep) -> bool {
    let event_has_content = step.tool_event.as_ref().is_some_and(|event| {
        [
            event.tool_name.as_deref(),
            event.status.as_deref(),
            event.input_summary.as_deref(),
            event.output_summary.as_deref(),
            event.error_summary.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|value| !value.trim().is_empty())
    });
    event_has_content
        || step
            .assistant_output
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
}

fn validate_trace(trace: &Trace, label: &str, require_success: bool) -> Result<(), String> {
    for (value, field) in [
        (trace.run_id.as_str(), "run_id"),
        (trace.task_group_id.as_str(), "task_group_id"),
        (trace.rubric_id.as_str(), "rubric_id"),
        (trace.outcome_locator.as_str(), "outcome_locator"),
    ] {
        nonempty(value, &format!("{label}.{field}"))?;
    }
    nonempty(&trace.question, &format!("{label}.question"))?;
    if require_success && trace.outcome != Outcome::Success {
        return Err(format!(
            "{label} must have a rubric-confirmed successful outcome"
        ));
    }
    if require_success && trace.contributing_step_ids.is_some() {
        return Err(format!(
            "{label}.contributing_step_ids must not be used for one-class training"
        ));
    }
    if trace.outcome != Outcome::Failure && trace.contributing_step_ids.is_some() {
        return Err(format!(
            "{label}.contributing_step_ids may annotate failure targets only"
        ));
    }
    if trace.original_step_ids.is_empty() {
        return Err(format!("{label}.original_step_ids must not be empty"));
    }
    let original = trace
        .original_step_ids
        .iter()
        .enumerate()
        .map(|(index, id)| {
            nonempty(id, &format!("{label}.original_step_ids[{index}]"))?;
            Ok((id.as_str(), index))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    if original.len() != trace.original_step_ids.len() {
        return Err(format!("{label}.original_step_ids contains duplicates"));
    }
    let mut seen = BTreeSet::new();
    let mut previous = None;
    for (index, step) in trace.steps.iter().enumerate() {
        nonempty(&step.step_id, &format!("{label}.steps[{index}].step_id"))?;
        nonempty(
            &step.evidence_locator,
            &format!("{label}.steps[{index}].evidence_locator"),
        )?;
        let Some(position) = original.get(step.step_id.as_str()).copied() else {
            return Err(format!(
                "{label}.steps[{index}] is absent from original_step_ids"
            ));
        };
        if !seen.insert(step.step_id.as_str()) {
            return Err(format!("{label}.steps contains duplicate step IDs"));
        }
        if previous.is_some_and(|prior| position <= prior) {
            return Err(format!("{label}.steps are not in original step order"));
        }
        previous = Some(position);
    }
    if let Some(contributing_step_ids) = &trace.contributing_step_ids {
        if contributing_step_ids
            .iter()
            .any(|id| !original.contains_key(id.as_str()))
        {
            return Err(format!(
                "{label}.contributing_step_ids contains an unknown step ID"
            ));
        }
        if contributing_step_ids.iter().collect::<BTreeSet<_>>().len()
            != contributing_step_ids.len()
        {
            return Err(format!("{label}.contributing_step_ids contains duplicates"));
        }
    }
    Ok(())
}

fn validate_request(request: &Request) -> Result<(), String> {
    if request.schema != REQUEST_SCHEMA {
        return Err(format!("unsupported request schema: {}", request.schema));
    }
    nonempty(&request.corpus_revision, "corpus_revision")?;
    if !is_revision_sha(&request.proxy_model_revision)
        || !is_revision_sha(&request.tokenizer_revision)
        || request.proxy_model_revision != request.tokenizer_revision
    {
        return Err(
            "proxy_model_revision and tokenizer_revision must match the same immutable 40-digit local snapshot revision".into(),
        );
    }
    if !request.conformal_alpha.is_finite()
        || !(0.0 < request.conformal_alpha && request.conformal_alpha < 1.0)
    {
        return Err("conformal_alpha must be finite and strictly between 0 and 1".into());
    }
    for (name, traces) in [
        ("train", request.splits.train.as_slice()),
        ("model_selection", request.splits.model_selection.as_slice()),
        ("calibration", request.splits.calibration.as_slice()),
        ("targets", request.splits.targets.as_slice()),
    ] {
        if traces.is_empty() {
            return Err(format!("splits.{name} must not be empty"));
        }
    }
    let mut run_ids = BTreeSet::new();
    let mut group_owners = BTreeMap::<&str, &str>::new();
    for (split, traces, require_success) in [
        ("train", request.splits.train.as_slice(), true),
        (
            "model_selection",
            request.splits.model_selection.as_slice(),
            true,
        ),
        ("calibration", request.splits.calibration.as_slice(), true),
        ("targets", request.splits.targets.as_slice(), false),
    ] {
        for (index, trace) in traces.iter().enumerate() {
            validate_trace(trace, &format!("splits.{split}[{index}]"), require_success)?;
            if !run_ids.insert(trace.run_id.as_str()) {
                return Err(format!(
                    "run_id {} occurs in more than one split",
                    trace.run_id
                ));
            }
            if let Some(previous) = group_owners.get(trace.task_group_id.as_str()) {
                if *previous != split {
                    return Err(format!(
                        "task_group_id {} crosses {previous} and {split} splits",
                        trace.task_group_id
                    ));
                }
            } else {
                group_owners.insert(trace.task_group_id.as_str(), split);
            }
            if split == "targets" {
                match request.mode {
                    Mode::FailureAttribution if trace.outcome != Outcome::Failure => {
                        return Err(format!(
                            "failure_attribution target {} must have a rubric-confirmed failure",
                            trace.run_id
                        ));
                    }
                    Mode::Detection => {}
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn validate_revision(root: &Path) -> Result<PathBuf, String> {
    let root = fs::canonicalize(root).map_err(|error| format!("resolve OAT source: {error}"))?;
    for relative in [
        "run_pipeline.py",
        "extract_states.py",
        "data_pipeline.py",
        "train.py",
        "models/oat.py",
        "LICENSE",
    ] {
        if !root.join(relative).is_file() {
            return Err(format!("pinned OAT source is missing {relative}"));
        }
    }
    let revision = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|error| format!("inspect OAT source revision: {error}"))?;
    if !revision.status.success()
        || String::from_utf8_lossy(&revision.stdout).trim() != UPSTREAM_REVISION
    {
        return Err(format!("OAT source must be pinned at {UPSTREAM_REVISION}"));
    }
    let status = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()
        .map_err(|error| format!("inspect OAT source state: {error}"))?;
    if !status.status.success() || !status.stdout.is_empty() {
        return Err("OAT source checkout must be clean at the pinned revision".into());
    }
    Ok(root)
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn provider_request_bytes(request: &Request) -> Result<Vec<u8>, String> {
    let mut sanitized = request.clone();
    for trace in sanitized
        .splits
        .train
        .iter_mut()
        .chain(sanitized.splits.model_selection.iter_mut())
        .chain(sanitized.splits.calibration.iter_mut())
        .chain(sanitized.splits.targets.iter_mut())
    {
        trace.contributing_step_ids = None;
    }
    serde_json::to_vec(&sanitized)
        .map_err(|error| format!("serialize selected OAT provider request: {error}"))
}

fn finite_nonnegative(value: f64, label: &str) -> Result<(), String> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(format!("provider returned invalid {label}"))
    }
}

fn evaluate_target(trace: &Trace, rows: &[Value], coverage_complete: bool, mode: Mode) -> Value {
    if !coverage_complete {
        return json!({"status":"incomplete_coverage"});
    }
    let scored = rows
        .iter()
        .filter(|row| row["status"] == "scored")
        .collect::<Vec<_>>();
    if trace.outcome == Outcome::Success && mode == Mode::Detection {
        if scored.is_empty() {
            return json!({"status":"no_scored_steps"});
        }
        let selected = scored.iter().filter(|row| row["selected"] == true).count();
        return json!({
            "status":"complete",
            "normal_run_false_alarm": selected > 0,
            "normal_step_false_positive_rate": selected as f64 / scored.len() as f64,
        });
    }
    if trace.outcome != Outcome::Failure {
        return json!({"status":"outcome_unknown"});
    }
    let Some(labels) = &trace.contributing_step_ids else {
        return json!({"status":"labels_unavailable"});
    };
    if scored.is_empty() {
        return json!({"status":"no_scored_steps"});
    }
    let labels = labels.iter().map(String::as_str).collect::<BTreeSet<_>>();
    if labels.is_empty() {
        return json!({"status":"no_positive_labels"});
    }
    let selected = scored
        .iter()
        .filter(|row| row["selected"] == true)
        .map(|row| row["step_id"].as_str().unwrap_or(""))
        .collect::<BTreeSet<_>>();
    let true_positive = selected.intersection(&labels).count();
    let precision = if selected.is_empty() {
        0.0
    } else {
        true_positive as f64 / selected.len() as f64
    };
    let recall = true_positive as f64 / labels.len() as f64;
    let f1 = if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    };
    let mut ranked = scored
        .iter()
        .map(|row| {
            (
                row["score"].as_f64().unwrap_or(f64::NAN),
                labels.contains(row["step_id"].as_str().unwrap_or("")),
            )
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.0.total_cmp(&left.0));
    let mut seen = 0usize;
    let mut hits = 0usize;
    let mut prior_hits = 0usize;
    let mut auprc = 0.0;
    let mut index = 0;
    while index < ranked.len() {
        let score = ranked[index].0;
        while index < ranked.len() && ranked[index].0 == score {
            seen += 1;
            if ranked[index].1 {
                hits += 1;
            }
            index += 1;
        }
        let recall_increment = (hits - prior_hits) as f64 / labels.len() as f64;
        auprc += recall_increment * hits as f64 / seen as f64;
        prior_hits = hits;
    }
    json!({
        "status":"complete",
        "step_precision":precision,
        "step_recall":recall,
        "step_f1":f1,
        "step_auprc":auprc,
    })
}

fn status_rule_selected(step: &TraceStep) -> bool {
    step.tool_event.as_ref().is_some_and(|event| {
        event.status.as_deref().is_some_and(|status| {
            matches!(
                status.trim().to_ascii_lowercase().as_str(),
                "error" | "fail" | "failed" | "failure" | "timeout" | "exception"
            )
        }) || event
            .error_summary
            .as_deref()
            .is_some_and(|summary| !summary.trim().is_empty())
    })
}

fn normal_detection_summary(targets: &[Value], method: &str) -> Value {
    let complete = targets
        .iter()
        .filter(|target| target["outcome"] == "success")
        .filter_map(|target| {
            if method == "oat" {
                (target["coverage"] == "complete").then_some((
                    target["selected_step_count"].as_u64().unwrap_or(0),
                    target["scored_step_count"].as_u64().unwrap_or(0),
                ))
            } else {
                let baseline = &target["baselines"][method];
                (baseline["coverage"] == "complete").then_some((
                    baseline["steps"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|step| step["selected"] == true)
                        .count() as u64,
                    baseline["steps"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|step| step["status"] == "scored")
                        .count() as u64,
                ))
            }
        })
        .collect::<Vec<_>>();
    let false_alarm_runs = complete
        .iter()
        .filter(|(selected, _)| *selected > 0)
        .count();
    let selected_steps = complete.iter().map(|(selected, _)| *selected).sum::<u64>();
    let scored_steps = complete.iter().map(|(_, scored)| *scored).sum::<u64>();
    json!({
        "complete_normal_runs": complete.len(),
        "normal_runs_with_candidates": false_alarm_runs,
        "normal_run_false_alarm_rate": if complete.is_empty() { None } else { Some(false_alarm_runs as f64 / complete.len() as f64) },
        "scored_normal_steps": scored_steps,
        "selected_normal_steps": selected_steps,
        "normal_step_false_positive_rate": if scored_steps == 0 { None } else { Some(selected_steps as f64 / scored_steps as f64) },
    })
}

fn failure_metric_summary(targets: &[Value], method: &str) -> Value {
    let evaluations = targets
        .iter()
        .filter(|target| target["outcome"] == "failure")
        .filter_map(|target| {
            let evaluation = if method == "oat" {
                &target["evaluation"]
            } else {
                &target["baseline_evaluation"][method]
            };
            (evaluation["status"] == "complete").then_some(evaluation)
        })
        .collect::<Vec<_>>();
    let macro_mean = |field: &str| -> Option<f64> {
        let values = evaluations
            .iter()
            .filter_map(|evaluation| evaluation[field].as_f64())
            .collect::<Vec<_>>();
        (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
    };
    let annotated_failure_runs = targets
        .iter()
        .filter(|target| {
            target["outcome"] == "failure" && target["evaluation"]["annotations_available"] == true
        })
        .count();
    json!({
        "status": if evaluations.is_empty() { "unavailable" } else { "complete" },
        "annotated_failure_runs": annotated_failure_runs,
        "evaluated_failure_runs": evaluations.len(),
        "macro_step_precision": macro_mean("step_precision"),
        "macro_step_recall": macro_mean("step_recall"),
        "macro_step_f1": macro_mean("step_f1"),
        "macro_step_auprc": macro_mean("step_auprc"),
    })
}

fn validate_provider(request: &Request, mut response: ProviderResponse) -> Result<Value, String> {
    if response.schema != RESPONSE_SCHEMA
        || response.status != "complete"
        || response.upstream_revision != UPSTREAM_REVISION
    {
        return Err(
            "OAT provider identity or completion status does not match the pinned contract".into(),
        );
    }
    if response.model.proxy_model_revision != request.proxy_model_revision
        || response.model.tokenizer_revision != request.tokenizer_revision
        || response.model.layer != -1
        || response.model.aggregation != "mean"
        || response.model.latent_dim != 64
        || response.model.interpolation != "cubic"
        || response.model.solver != "euler"
        || !response.model.control_gate
        || response.model.coral_alignment
    {
        return Err(
            "OAT provider preprocessing or model settings do not match the selected route".into(),
        );
    }
    if response.calibration.corpus_revision != request.corpus_revision
        || response.calibration.conformal_alpha != request.conformal_alpha
        || response.calibration.fallback_min_detections != 0
        || response.calibration.score_normalization != "trajectory_median_mad"
        || response.calibration.coverage_claim != "not_established_for_dependent_steps"
        || !response.calibration.threshold.is_finite()
    {
        return Err("OAT provider calibration does not match the no-fallback route".into());
    }
    if response.training.seed != request.seed || response.training.best_epoch == 0 {
        return Err(
            "OAT provider training provenance is incomplete or does not match the request".into(),
        );
    }
    if response.simple_representation.method != "train_success_centroid_l2"
        || response.simple_representation.fallback_min_detections != 0
        || response.simple_representation.score_normalization != "trajectory_median_mad"
        || !response.simple_representation.threshold.is_finite()
        || response.simple_representation.revision.trim().is_empty()
    {
        return Err(
            "simple representation baseline does not match its calibrated no-fallback contract"
                .into(),
        );
    }
    for (value, name) in [
        (response.timing.model_load_ms, "model_load_ms"),
        (response.timing.extraction_ms, "extraction_ms"),
        (response.timing.preprocessing_ms, "preprocessing_ms"),
        (response.timing.baseline_ms, "baseline_ms"),
        (response.timing.training_ms, "training_ms"),
        (response.timing.calibration_ms, "calibration_ms"),
        (response.timing.scoring_ms, "scoring_ms"),
    ] {
        finite_nonnegative(value, name)?;
    }
    if response.model.revision.trim().is_empty() || response.calibration.revision.trim().is_empty()
    {
        return Err("OAT provider omitted model or calibration revision".into());
    }

    let target_inputs = request
        .splits
        .targets
        .iter()
        .map(|trace| (trace.run_id.as_str(), trace))
        .collect::<BTreeMap<_, _>>();
    let target_positions = request
        .splits
        .targets
        .iter()
        .enumerate()
        .map(|(index, trace)| (trace.run_id.as_str(), index))
        .collect::<BTreeMap<_, _>>();
    let simple_targets = response
        .simple_representation
        .targets
        .iter()
        .map(|target| (target.run_id.as_str(), target))
        .collect::<BTreeMap<_, _>>();
    if simple_targets.len() != response.simple_representation.targets.len()
        || simple_targets.len() != target_inputs.len()
    {
        return Err("simple representation baseline omitted or duplicated target runs".into());
    }
    let mut seen_targets = BTreeSet::<String>::new();
    let mut targets = Vec::with_capacity(response.targets.len());
    for target in response.targets.drain(..) {
        let Some(input) = target_inputs.get(target.run_id.as_str()) else {
            return Err("OAT provider returned an unknown target run_id".into());
        };
        if !seen_targets.insert(target.run_id.clone()) {
            return Err("OAT provider returned a target run_id more than once".into());
        }
        let Some(simple_target) = simple_targets.get(target.run_id.as_str()) else {
            return Err("simple representation baseline omitted a target run_id".into());
        };
        if simple_target.extraction_status != target.extraction_status {
            return Err(format!(
                "OAT and simple representation coverage differ for {}",
                target.run_id
            ));
        }
        let score_map = target
            .scored
            .iter()
            .map(|step| (step.step_id.as_str(), step))
            .collect::<BTreeMap<_, _>>();
        if score_map.len() != target.scored.len() {
            return Err(format!(
                "OAT provider returned duplicate step IDs for {}",
                target.run_id
            ));
        }
        let simple_score_map = simple_target
            .scored
            .iter()
            .map(|step| (step.step_id.as_str(), step))
            .collect::<BTreeMap<_, _>>();
        if simple_score_map.len() != simple_target.scored.len()
            || simple_score_map.keys().copied().collect::<BTreeSet<_>>()
                != score_map.keys().copied().collect::<BTreeSet<_>>()
        {
            return Err(format!(
                "simple representation baseline has a different step mapping for {}",
                target.run_id
            ));
        }
        for score in simple_target.scored.iter() {
            if !score.score.is_finite()
                || score.selected != (score.score > response.simple_representation.threshold)
            {
                return Err(format!(
                    "simple representation baseline returned invalid scores for {}",
                    target.run_id
                ));
            }
        }
        let allowed_ids = input
            .steps
            .iter()
            .filter(|step| has_observable_step_content(step))
            .map(|step| step.step_id.as_str())
            .collect::<BTreeSet<_>>();
        if score_map
            .keys()
            .any(|step_id| !allowed_ids.contains(*step_id))
        {
            return Err(format!(
                "OAT provider returned an unmapped step for {}",
                target.run_id
            ));
        }
        let missing_observable = allowed_ids
            .iter()
            .any(|step_id| !score_map.contains_key(*step_id));
        match target.extraction_status.as_str() {
            "complete" if missing_observable => {
                return Err(format!(
                    "OAT provider omitted an observable step without an extraction status for {}",
                    target.run_id
                ));
            }
            "truncated" if !missing_observable => {
                return Err(format!(
                    "OAT provider marked complete step coverage as truncated for {}",
                    target.run_id
                ));
            }
            "failed" if !target.scored.is_empty() => {
                return Err(format!(
                    "OAT provider returned scores for a failed extraction on {}",
                    target.run_id
                ));
            }
            "complete" | "truncated" | "failed" => {}
            _ => return Err("OAT provider returned an invalid extraction status".into()),
        }
        let mut unknown = Vec::new();
        let mut unknown_steps = Vec::new();
        let mut rows = Vec::with_capacity(input.original_step_ids.len());
        let mut status_rule_rows = Vec::with_capacity(input.original_step_ids.len());
        let mut status_rule_unknown = Vec::new();
        let mut simple_rows = Vec::with_capacity(input.original_step_ids.len());
        let mut simple_unknown = Vec::new();
        for step_id in &input.original_step_ids {
            let Some(step_input) = input
                .steps
                .iter()
                .find(|step| step.step_id == *step_id && has_observable_step_content(step))
            else {
                unknown.push(step_id.clone());
                status_rule_unknown.push(step_id.clone());
                simple_unknown.push(step_id.clone());
                let reason = "input_unobservable";
                unknown_steps.push(
                    json!({"step_id":step_id,"reason":reason,"evidence_locator":Value::Null}),
                );
                rows.push(json!({"step_id":step_id,"status":"unknown","unknown_reason":reason,"selected":false,"evidence_locator":Value::Null}));
                status_rule_rows.push(json!({"step_id":step_id,"status":"unknown","selected":false,"evidence_locator":Value::Null}));
                simple_rows.push(json!({"step_id":step_id,"status":"unknown","selected":false,"evidence_locator":Value::Null}));
                continue;
            };
            let status_selected = status_rule_selected(step_input);
            status_rule_rows.push(json!({
                "step_id": step_id,
                "status": "scored",
                "score": if status_selected { 1.0 } else { 0.0 },
                "threshold": 0.5,
                "selected": status_selected,
                "evidence_locator": step_input.evidence_locator,
            }));
            if let Some(simple_score) = simple_score_map.get(step_id.as_str()) {
                simple_rows.push(json!({
                    "step_id": step_id,
                    "status": "scored",
                    "score": simple_score.score,
                    "threshold": response.simple_representation.threshold,
                    "selected": simple_score.selected,
                    "evidence_locator": step_input.evidence_locator,
                }));
            } else {
                simple_unknown.push(step_id.clone());
                let reason = match simple_target.extraction_status.as_str() {
                    "truncated" => "extractor_truncated",
                    "failed" => "extraction_failed",
                    _ => "provider_omitted_score",
                };
                simple_rows.push(json!({"step_id":step_id,"status":"unknown","unknown_reason":reason,"selected":false,"evidence_locator":step_input.evidence_locator}));
            }
            let Some(score) = score_map.get(step_id.as_str()) else {
                unknown.push(step_id.clone());
                let reason = match target.extraction_status.as_str() {
                    "truncated" => "extractor_truncated",
                    "failed" => "extraction_failed",
                    _ => "provider_omitted_score",
                };
                unknown_steps.push(json!({"step_id":step_id,"reason":reason,"evidence_locator":step_input.evidence_locator}));
                rows.push(json!({"step_id":step_id,"status":"unknown","unknown_reason":reason,"selected":false,"evidence_locator":step_input.evidence_locator}));
                continue;
            };
            if !score.score.is_finite() {
                return Err("provider returned a non-finite step score".into());
            }
            let expected_selected = score.score > response.calibration.threshold;
            if score.selected != expected_selected {
                return Err(format!(
                    "OAT provider applied a non-threshold selection for {}",
                    step_id
                ));
            }
            rows.push(json!({
                "step_id": step_id,
                "original_sequence_index": input.original_step_ids.iter().position(|id| id == step_id),
                "status": "scored",
                "score": score.score,
                "threshold": response.calibration.threshold,
                "selected": score.selected,
                "evidence_locator": step_input.evidence_locator,
            }));
        }
        let coverage_complete = unknown.is_empty();
        let mut evaluation = evaluate_target(input, &rows, coverage_complete, request.mode);
        evaluation["annotations_available"] = json!(input.contributing_step_ids.is_some());
        let mut status_rule_evaluation = evaluate_target(
            input,
            &status_rule_rows,
            status_rule_unknown.is_empty(),
            request.mode,
        );
        status_rule_evaluation["annotations_available"] =
            json!(input.contributing_step_ids.is_some());
        let mut simple_evaluation =
            evaluate_target(input, &simple_rows, simple_unknown.is_empty(), request.mode);
        simple_evaluation["annotations_available"] = json!(input.contributing_step_ids.is_some());
        targets.push(json!({
            "run_id": target.run_id,
            "outcome": input.outcome,
            "rubric_id": input.rubric_id,
            "outcome_locator": input.outcome_locator,
            "mode": request.mode,
            "extraction_status": target.extraction_status,
            "original_step_count": input.original_step_ids.len(),
            "scored_step_count": rows.iter().filter(|row| row["status"] == "scored").count(),
            "unknown_step_ids": unknown,
            "unknown_steps": unknown_steps,
            "coverage": if unknown.is_empty() { "complete" } else { "partial" },
            "selected_step_count": rows.iter().filter(|row| row["selected"] == true).count(),
            "evaluation": evaluation,
            "baseline_evaluation": {
                "status_rule": status_rule_evaluation,
                "simple_representation": simple_evaluation,
            },
            "baselines": {
                "status_rule": {
                    "method": "visible_tool_event_error_status",
                    "threshold": 0.5,
                    "coverage": if status_rule_unknown.is_empty() { "complete" } else { "partial" },
                    "unknown_step_ids": status_rule_unknown,
                    "steps": status_rule_rows,
                },
                "simple_representation": {
                    "method": response.simple_representation.method,
                    "revision": response.simple_representation.revision,
                    "threshold": response.simple_representation.threshold,
                    "fallback_min_detections": response.simple_representation.fallback_min_detections,
                    "score_normalization": response.simple_representation.score_normalization,
                    "coverage": if simple_unknown.is_empty() { "complete" } else { "partial" },
                    "unknown_step_ids": simple_unknown,
                    "steps": simple_rows,
                },
            },
            "steps": rows,
        }));
    }
    if seen_targets.len() != target_inputs.len() {
        return Err("OAT provider omitted one or more target runs".into());
    }
    targets.sort_by_key(|target| {
        target_positions
            .get(target["run_id"].as_str().unwrap_or(""))
            .copied()
            .unwrap_or(usize::MAX)
    });
    let coverage_original_steps = targets
        .iter()
        .map(|target| target["original_step_count"].as_u64().unwrap_or(0))
        .sum::<u64>();
    let coverage_scored_steps = targets
        .iter()
        .map(|target| target["scored_step_count"].as_u64().unwrap_or(0))
        .sum::<u64>();
    let coverage_unknown_steps = coverage_original_steps.saturating_sub(coverage_scored_steps);
    let normal_detection_summary = if request.mode == Mode::Detection {
        json!({
            "oat": normal_detection_summary(&targets, "oat"),
            "status_rule": normal_detection_summary(&targets, "status_rule"),
            "simple_representation": normal_detection_summary(&targets, "simple_representation"),
            "llm_review": {"status":"not_run_offline"},
        })
    } else {
        Value::Null
    };
    let failure_attribution_summary = json!({
        "oat": failure_metric_summary(&targets, "oat"),
        "status_rule": failure_metric_summary(&targets, "status_rule"),
        "simple_representation": failure_metric_summary(&targets, "simple_representation"),
        "llm_review": {"status":"not_run_offline"},
    });
    Ok(json!({
        "schema": ARTIFACT_SCHEMA,
        "status": if targets.iter().all(|target| target["coverage"] == "complete") { "complete" } else { "partial" },
        "mode": request.mode,
        "upstream": {
            "repository": "deeplearning-wisc/OAT",
            "revision": UPSTREAM_REVISION,
            "license": "MIT",
            "implementation": "question-conditioned gated Neural CDE",
        },
        "model": response.model,
        "calibration": response.calibration,
        "training": {
            "corpus_revision": request.corpus_revision,
            "train_run_ids": request.splits.train.iter().map(|trace| &trace.run_id).collect::<Vec<_>>(),
            "model_selection_run_ids": request.splits.model_selection.iter().map(|trace| &trace.run_id).collect::<Vec<_>>(),
            "calibration_run_ids": request.splits.calibration.iter().map(|trace| &trace.run_id).collect::<Vec<_>>(),
            "seed": response.training.seed,
            "best_epoch": response.training.best_epoch,
        },
        "baselines": {
            "status_rule": {
                "method": "visible_tool_event_error_status",
                "threshold": 0.5,
                "training_data": "none",
            },
            "simple_representation": {
                "method": response.simple_representation.method,
                "revision": response.simple_representation.revision,
                "threshold": response.simple_representation.threshold,
                "fallback_min_detections": response.simple_representation.fallback_min_detections,
                "score_normalization": response.simple_representation.score_normalization,
            },
            "llm_review": {"status":"not_run_offline"},
        },
        "timing": response.timing,
        "cache": {
            "hidden_states": "disabled",
            "model_weights": "disabled",
            "trusted_model_code": "temporary_per_run",
        },
        "coral_alignment": false,
        "conformal_fallback_min_detections": 0,
        "formal_false_positive_claim": false,
        "coverage_summary": {
            "target_runs": targets.len(),
            "complete_target_runs": targets.iter().filter(|target| target["coverage"] == "complete").count(),
            "partial_target_runs": targets.iter().filter(|target| target["coverage"] == "partial").count(),
            "original_steps": coverage_original_steps,
            "scored_steps": coverage_scored_steps,
            "unknown_steps": coverage_unknown_steps,
            "step_coverage": if coverage_original_steps == 0 { None } else { Some(coverage_scored_steps as f64 / coverage_original_steps as f64) },
        },
        "normal_detection_summary": normal_detection_summary,
        "failure_attribution_summary": failure_attribution_summary,
        "interpretation": "Selected steps are investigation candidates, not established causes.",
        "targets": targets,
    }))
}

fn provider_response(
    options: &Options,
    request_bytes: &[u8],
    oat_root: &Path,
    proxy_model: &Path,
) -> Result<(ProviderResponse, f64), String> {
    let started = Instant::now();
    let mut child = Command::new(&options.provider)
        .args(["oat-diagnose", "--oat-root"])
        .arg(oat_root)
        .args(["--proxy-model"])
        .arg(proxy_model)
        .args(["--device", &options.device])
        .env("HF_HUB_OFFLINE", "1")
        .env("TRANSFORMERS_OFFLINE", "1")
        .env("HF_DATASETS_OFFLINE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                "OAT provider is unavailable; install the optional agent-canon-python-provider in the selected runtime".to_owned()
            } else {
                format!("start OAT provider: {error}")
            }
        })?;
    child
        .stdin
        .take()
        .ok_or_else(|| "OAT provider stdin is unavailable".to_owned())?
        .write_all(request_bytes)
        .map_err(|error| format!("send selected trace bundle to local OAT provider: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("wait for OAT provider: {error}"))?;
    let elapsed = started.elapsed().as_secs_f64() * 1000.0;
    if !output.status.success() {
        let status = serde_json::from_slice::<Value>(&output.stdout).ok();
        if status
            .as_ref()
            .is_some_and(|value| value["status"] == "unavailable")
        {
            return Err("OAT model or required Python packages are unavailable locally; no download was attempted".into());
        }
        return Err("pinned OAT provider failed; no diagnostic artifact was written".into());
    }
    let response = serde_json::from_slice(&output.stdout).map_err(|_| {
        "OAT provider returned invalid JSON; no diagnostic artifact was written".to_owned()
    })?;
    Ok((response, elapsed))
}

fn run(options: Options) -> Result<(PathBuf, Value, f64), String> {
    let root =
        fs::canonicalize(&options.root).map_err(|error| format!("resolve source root: {error}"))?;
    let runtime = crate::runtime_boundary::RuntimeArtifactBoundary::for_source(
        &root,
        options.runtime_root.as_deref(),
        true,
    )?;
    let input_path = fs::canonicalize(&options.input)
        .map_err(|error| format!("resolve input trace bundle: {error}"))?;
    let input_meta = fs::metadata(&input_path)
        .map_err(|error| format!("inspect input trace bundle: {error}"))?;
    if input_meta.len() > MAX_REQUEST_BYTES {
        return Err(format!(
            "input trace bundle exceeds the {MAX_REQUEST_BYTES}-byte limit"
        ));
    }
    let input_bytes =
        fs::read(&input_path).map_err(|error| format!("read input trace bundle: {error}"))?;
    let request: Request = serde_json::from_slice(&input_bytes)
        .map_err(|error| format!("parse input trace bundle: {error}"))?;
    validate_request(&request)?;
    let provider_request = provider_request_bytes(&request)?;
    let oat_root = validate_revision(&options.oat_root)?;
    let proxy_model = fs::canonicalize(&options.proxy_model)
        .map_err(|error| format!("resolve local proxy model: {error}"))?;
    if !proxy_model.is_dir()
        || proxy_model.file_name().and_then(|name| name.to_str())
            != Some(request.proxy_model_revision.as_str())
        || proxy_model
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            != Some("snapshots")
    {
        return Err("--proxy-model must name the local Hugging Face snapshots/<revision> directory matching the request".into());
    }
    let (response, end_to_end_ms) =
        provider_response(&options, &provider_request, &oat_root, &proxy_model)?;
    let artifact = validate_provider(&request, response)?;
    let mut artifact = artifact;
    let digest_traces = |traces: &[Trace]| -> Result<String, String> {
        let bytes = serde_json::to_vec(traces)
            .map_err(|error| format!("serialize cohort digest input: {error}"))?;
        Ok(sha256(&bytes))
    };
    let train_digest = digest_traces(&request.splits.train)?;
    let selection_digest = digest_traces(&request.splits.model_selection)?;
    let calibration_digest = digest_traces(&request.splits.calibration)?;
    let target_digest = digest_traces(&request.splits.targets)?;
    let provider_model_revision = artifact["model"]["revision"].clone();
    let model_revision_material = json!({
        "provider_model_revision": provider_model_revision,
        "oat_revision": UPSTREAM_REVISION,
        "corpus_revision": request.corpus_revision,
        "proxy_model_revision": request.proxy_model_revision,
        "tokenizer_revision": request.tokenizer_revision,
        "train_sha256": train_digest,
        "model_selection_sha256": selection_digest,
        "seed": request.seed,
    });
    let model_revision = format!(
        "sha256:{}",
        sha256(&serde_json::to_vec(&model_revision_material).map_err(|error| error.to_string())?)
    );
    let provider_calibration_revision = artifact["calibration"]["revision"].clone();
    let calibration_revision_material = json!({
        "provider_calibration_revision": provider_calibration_revision,
        "model_revision": model_revision,
        "calibration_sha256": calibration_digest,
        "conformal_alpha": request.conformal_alpha,
    });
    let calibration_revision = format!(
        "sha256:{}",
        sha256(
            &serde_json::to_vec(&calibration_revision_material)
                .map_err(|error| error.to_string())?
        )
    );
    let provider_simple_revision =
        artifact["baselines"]["simple_representation"]["revision"].clone();
    let simple_revision_material = json!({
        "provider_revision": provider_simple_revision,
        "method": artifact["baselines"]["simple_representation"]["method"],
        "oat_revision": UPSTREAM_REVISION,
        "corpus_revision": request.corpus_revision,
        "proxy_model_revision": request.proxy_model_revision,
        "tokenizer_revision": request.tokenizer_revision,
        "train_sha256": train_digest,
        "calibration_sha256": calibration_digest,
        "conformal_alpha": request.conformal_alpha,
    });
    let simple_revision = format!(
        "sha256:{}",
        sha256(&serde_json::to_vec(&simple_revision_material).map_err(|error| error.to_string())?)
    );
    artifact["model"]["provider_revision"] = provider_model_revision;
    artifact["model"]["revision"] = json!(model_revision);
    artifact["calibration"]["provider_revision"] = provider_calibration_revision;
    artifact["calibration"]["revision"] = json!(calibration_revision);
    artifact["baselines"]["simple_representation"]["provider_revision"] = provider_simple_revision;
    artifact["baselines"]["simple_representation"]["revision"] = json!(simple_revision);
    artifact["training"]["train_data_sha256"] = json!(train_digest);
    artifact["training"]["model_selection_data_sha256"] = json!(selection_digest);
    artifact["calibration"]["calibration_data_sha256"] = json!(calibration_digest);
    artifact["targets_sha256"] = json!(target_digest);
    for target in artifact["targets"].as_array_mut().into_iter().flatten() {
        target["baselines"]["simple_representation"]["revision"] = json!(simple_revision);
    }
    let now = time::OffsetDateTime::now_utc();
    let timestamp = now
        .format(&time::format_description::well_known::Rfc3339)
        .map_err(|error| format!("format diagnostic timestamp: {error}"))?;
    let timestamp_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let digest = sha256(&input_bytes);
    artifact["created_at"] = json!(timestamp);
    artifact["input_sha256"] = json!(digest);
    artifact["diagnostic_id"] = json!(format!("{}-{}", &digest[..12], timestamp_ns));
    artifact["timing"]["end_to_end_ms"] = json!(end_to_end_ms);
    let mut bytes = serde_json::to_vec(&artifact).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    let path = runtime.append_bytes(Path::new(DEFAULT_OUTPUT), &bytes, 0o600)?;
    Ok((path, artifact, end_to_end_ms))
}

pub fn run_cli(args: &[String]) -> i32 {
    match parse_options(args) {
        Ok(options) => match run(options) {
            Ok((path, artifact, end_to_end_ms)) => {
                let target_count = artifact["targets"].as_array().map_or(0, Vec::len);
                let selected_count = artifact["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|target| target["selected_step_count"].as_u64().unwrap_or(0))
                    .sum::<u64>();
                let unknown_count = artifact["targets"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|target| target["unknown_step_ids"].as_array().map_or(0, Vec::len))
                    .sum::<usize>();
                println!(
                    "OAT_STEP_DIAGNOSIS_STATUS={}",
                    artifact["status"].as_str().unwrap_or("unknown")
                );
                println!("OAT_STEP_DIAGNOSIS_TARGETS={target_count}");
                println!("OAT_STEP_DIAGNOSIS_SELECTED_STEPS={selected_count}");
                println!("OAT_STEP_DIAGNOSIS_UNKNOWN_STEPS={unknown_count}");
                println!("OAT_STEP_DIAGNOSIS_END_TO_END_MS={end_to_end_ms:.3}");
                println!("OAT_STEP_DIAGNOSIS_ARTIFACT={}", path.display());
                0
            }
            Err(error) => {
                eprintln!("agent-canon oat-step-diagnosis: {error}");
                if error.contains("provider is unavailable")
                    || error.contains("unavailable locally")
                {
                    3
                } else {
                    1
                }
            }
        },
        Err(error) if error.is_empty() => {
            println!("usage: agent-canon oat-step-diagnosis --input PATH --oat-root PATH --proxy-model LOCAL_SNAPSHOTS/REVISION [--provider PATH] [--device cpu|cuda] [--root PATH] [--runtime-root PATH]");
            0
        }
        Err(error) => {
            eprintln!("agent-canon oat-step-diagnosis: {error}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        evaluate_target, provider_request_bytes, status_rule_selected, validate_provider,
        validate_request, Mode, Request, ToolEvent, TraceStep, ARTIFACT_SCHEMA, REQUEST_SCHEMA,
        RESPONSE_SCHEMA, UPSTREAM_REVISION,
    };
    use serde_json::json;

    fn request(mode: &str, target_outcome: &str) -> Request {
        let value = json!({
            "schema": REQUEST_SCHEMA,
            "mode": mode,
            "corpus_revision": "corpus-r1",
            "proxy_model_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "tokenizer_revision": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "conformal_alpha": 0.2,
            "seed": 11,
            "splits": {
                "train": [trace("train-1", "group-a", "success")],
                "model_selection": [trace("selection-1", "group-b", "success")],
                "calibration": [trace("calibration-1", "group-c", "success")],
                "targets": [trace("target-1", "group-d", target_outcome)]
            }
        });
        serde_json::from_value(value).unwrap()
    }

    fn trace(run_id: &str, group: &str, outcome: &str) -> serde_json::Value {
        json!({
            "run_id": run_id,
            "task_group_id": group,
            "outcome": outcome,
            "rubric_id": "rubric-v1",
            "outcome_locator": "rubric/result",
            "question": "visible task question",
            "original_step_ids": ["step-a", "step-b"],
            "steps": [
                {"step_id":"step-a","evidence_locator":"trace/steps/0","tool_event":{"tool_name":"search","status":"ok"},"assistant_output":"visible response"},
                {"step_id":"step-b","evidence_locator":"trace/steps/1","assistant_output":"final visible output"}
            ]
        })
    }

    fn response(selected: bool) -> serde_json::Value {
        json!({
            "schema": RESPONSE_SCHEMA,
            "status": "complete",
            "upstream_revision": UPSTREAM_REVISION,
            "model": {
                "revision":"model-hash","proxy_model_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","tokenizer_revision":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "layer":-1,"aggregation":"mean","latent_dim":64,"interpolation":"cubic","solver":"euler",
                "control_gate":true,"coral_alignment":false
            },
            "calibration": {
                "revision":"calibration-hash","corpus_revision":"corpus-r1","conformal_alpha":0.2,
                "threshold":1.0,"fallback_min_detections":0,"score_normalization":"trajectory_median_mad",
                "coverage_claim":"not_established_for_dependent_steps"
            },
            "timing":{"model_load_ms":1.0,"extraction_ms":2.0,"preprocessing_ms":3.0,"baseline_ms":3.5,"training_ms":4.0,"calibration_ms":5.0,"scoring_ms":6.0},
            "training":{"best_epoch":5,"seed":11},
            "simple_representation":{
                "revision":"centroid-hash","method":"train_success_centroid_l2","threshold":1.0,
                "fallback_min_detections":0,"score_normalization":"trajectory_median_mad",
                "targets":[{"run_id":"target-1","extraction_status":"complete","scored":[
                    {"step_id":"step-a","score":if selected {2.0} else {0.5},"selected":selected},
                    {"step_id":"step-b","score":0.5,"selected":false}
                ]}]
            },
            "targets":[{"run_id":"target-1","extraction_status":"complete","scored":[
                {"step_id":"step-a","score":2.0,"selected":selected},
                {"step_id":"step-b","score":0.5,"selected":false}
            ]}]
        })
    }

    #[test]
    fn rejects_cross_split_group_leakage_and_unconfirmed_attribution_target() {
        let mut value = serde_json::to_value(request("detection", "success")).unwrap();
        value["splits"]["targets"][0]["task_group_id"] = json!("group-a");
        let leaked: Request = serde_json::from_value(value).unwrap();
        assert!(validate_request(&leaked).unwrap_err().contains("crosses"));
        assert!(validate_request(&request("failure_attribution", "success"))
            .unwrap_err()
            .contains("rubric-confirmed failure"));
    }

    #[test]
    fn maps_partial_provider_scores_to_original_ids_and_allows_empty_detection() {
        let mut input = serde_json::to_value(request("detection", "success")).unwrap();
        input["splits"]["targets"][0]["steps"]
            .as_array_mut()
            .unwrap()
            .pop();
        let input: Request = serde_json::from_value(input).unwrap();
        validate_request(&input).unwrap();
        let mut provider = response(false);
        provider["targets"][0]["scored"] = json!([
            {"step_id":"step-a","score":0.5,"selected":false}
        ]);
        provider["simple_representation"]["targets"][0]["scored"] = json!([
            {"step_id":"step-a","score":0.5,"selected":false}
        ]);
        let response: super::ProviderResponse = serde_json::from_value(provider).unwrap();
        let artifact = validate_provider(&input, response).unwrap();
        assert_eq!(artifact["schema"], ARTIFACT_SCHEMA);
        assert_eq!(artifact["targets"][0]["coverage"], "partial");
        assert_eq!(
            artifact["targets"][0]["unknown_step_ids"],
            json!(["step-b"])
        );
        assert_eq!(artifact["targets"][0]["selected_step_count"], 0);
    }

    #[test]
    fn rejects_provider_step_renumbering_and_forced_fallback() {
        let input = request("detection", "success");
        let mut invalid = response(true);
        invalid["targets"][0]["scored"][0]["step_id"] = json!("0");
        let provider: super::ProviderResponse = serde_json::from_value(invalid).unwrap();
        assert!(validate_provider(&input, provider)
            .unwrap_err()
            .contains("step mapping"));

        let mut invalid = response(true);
        invalid["targets"][0]["scored"][0]["score"] = json!(0.5);
        let provider: super::ProviderResponse = serde_json::from_value(invalid).unwrap();
        assert!(validate_provider(&input, provider)
            .unwrap_err()
            .contains("non-threshold selection"));
    }

    #[test]
    fn holds_failure_step_labels_out_of_provider_input_and_scores_oat_fixture_metrics() {
        let mut value = serde_json::to_value(request("detection", "failure")).unwrap();
        value["splits"]["targets"][0]["contributing_step_ids"] = json!(["step-a"]);
        let input: Request = serde_json::from_value(value).unwrap();
        validate_request(&input).unwrap();
        let provider_value: serde_json::Value =
            serde_json::from_slice(&provider_request_bytes(&input).unwrap()).unwrap();
        assert!(provider_value["splits"]["targets"][0]
            .get("contributing_step_ids")
            .is_none());
        let rows = vec![
            json!({"step_id":"step-a","status":"scored","score":2.0,"selected":true}),
            json!({"step_id":"step-b","status":"scored","score":0.5,"selected":false}),
        ];
        let metrics = evaluate_target(&input.splits.targets[0], &rows, true, Mode::Detection);
        assert_eq!(metrics["status"], "complete");
        assert_eq!(metrics["step_precision"], 1.0);
        assert_eq!(metrics["step_recall"], 1.0);
        assert_eq!(metrics["step_f1"], 1.0);
        assert_eq!(metrics["step_auprc"], 1.0);
    }

    #[test]
    fn normal_detection_allows_no_candidates_and_reports_step_false_positive_rate() {
        let input = request("detection", "success");
        let rows = vec![
            json!({"step_id":"step-a","status":"scored","score":0.5,"selected":false}),
            json!({"step_id":"step-b","status":"scored","score":0.4,"selected":false}),
        ];
        let metrics = evaluate_target(&input.splits.targets[0], &rows, true, Mode::Detection);
        assert_eq!(metrics["status"], "complete");
        assert_eq!(metrics["normal_run_false_alarm"], false);
        assert_eq!(metrics["normal_step_false_positive_rate"], 0.0);
    }

    #[test]
    fn status_baseline_only_selects_explicit_tool_failures() {
        let step = |status: &str, error_summary: Option<&str>| TraceStep {
            step_id: "step-a".into(),
            evidence_locator: "trace/steps/0".into(),
            tool_event: Some(ToolEvent {
                tool_name: Some("search".into()),
                status: Some(status.into()),
                input_summary: None,
                output_summary: None,
                error_summary: error_summary.map(str::to_owned),
            }),
            assistant_output: None,
        };
        assert!(!status_rule_selected(&step("ok", None)));
        assert!(status_rule_selected(&step("ERROR", None)));
        assert!(status_rule_selected(&step("ok", Some("timeout"))));
    }
}
