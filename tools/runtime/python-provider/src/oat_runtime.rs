// @dependency-start
// contract implementation
// responsibility Calls pinned third-party OAT extraction, training, calibration, and scoring APIs through PyO3.
// upstream design ../../../../documents/design/rust-agent-tool-migration.md keeps AgentCanon orchestration in Rust
// downstream implementation main.rs exposes the selected oat-diagnose provider operation
// @dependency-end

//! Calls the pinned third-party OAT implementation through its public Python modules.

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};
use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const OAT_REVISION: &str = "7aeefc14c7eacb53560b154fbf7e7ac112e980d2";
const REQUEST_SCHEMA: &str = "agent_canon.oat_request.v1";
const RESPONSE_SCHEMA: &str = "agent_canon.oat_provider_response.v1";

struct Options {
    oat_root: PathBuf,
    proxy_model: PathBuf,
    device: String,
}

struct SimpleBaseline {
    revision: String,
    threshold: f64,
    targets: Vec<Value>,
}

#[derive(Clone)]
struct PreparedTrace<'py> {
    values: Bound<'py, PyDict>,
    run_id: String,
    original_step_ids: Vec<String>,
    observed_step_ids: Vec<String>,
    extraction_status: String,
    scorable: bool,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut oat_root = None;
    let mut proxy_model = None;
    let mut device = "cpu".to_owned();
    let mut index = 0;
    while index < args.len() {
        let name = args[index].as_str();
        index += 1;
        let value = args
            .get(index)
            .ok_or_else(|| format!("argument {name}: expected one argument"))?;
        index += 1;
        match name {
            "--oat-root" => oat_root = Some(PathBuf::from(value)),
            "--proxy-model" => proxy_model = Some(PathBuf::from(value)),
            "--device" if matches!(value.as_str(), "cpu" | "cuda") => device = value.clone(),
            "--device" => return Err("argument --device: choose from cpu, cuda".into()),
            _ => return Err(format!("unrecognized argument: {name}")),
        }
    }
    Ok(Options {
        oat_root: oat_root.ok_or_else(|| "argument --oat-root is required".to_owned())?,
        proxy_model: proxy_model.ok_or_else(|| "argument --proxy-model is required".to_owned())?,
        device,
    })
}

fn verify_oat_root(root: &Path) -> Result<PathBuf, String> {
    let root =
        fs::canonicalize(root).map_err(|_| "OAT source directory is unavailable".to_owned())?;
    for path in [
        "run_pipeline.py",
        "extract_states.py",
        "data_pipeline.py",
        "train.py",
        "models/oat.py",
        "LICENSE",
    ] {
        if !root.join(path).is_file() {
            return Err("pinned OAT source is incomplete".into());
        }
    }
    let revision = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|_| "git is unavailable for OAT pin verification".to_owned())?;
    if !revision.status.success()
        || String::from_utf8_lossy(&revision.stdout).trim() != OAT_REVISION
    {
        return Err("OAT source must be at the selected pinned revision".into());
    }
    let status = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()
        .map_err(|_| "git is unavailable for OAT source-state verification".to_owned())?;
    if !status.status.success() || !status.stdout.is_empty() {
        return Err("OAT source checkout must be clean".into());
    }
    Ok(root)
}

fn verify_local_model(path: &Path, revision: &str) -> Result<PathBuf, String> {
    let path = fs::canonicalize(path).map_err(|_| "local proxy model is unavailable".to_owned())?;
    if revision.len() != 40
        || !revision.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !path.is_dir()
        || path.file_name().and_then(|name| name.to_str()) != Some(revision)
        || path
            .parent()
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            != Some("snapshots")
        || !path.join("config.json").is_file()
        || !path.join("tokenizer_config.json").is_file()
        || !["tokenizer.json", "vocab.json", "tokenizer.model"]
            .iter()
            .any(|name| path.join(name).is_file())
    {
        return Err("proxy model must be an existing local model and tokenizer directory".into());
    }
    Ok(path)
}

fn get_str<'a>(value: &'a Value, path: &[&str]) -> Result<&'a str, String> {
    path.iter()
        .try_fold(value, |value, key| value.get(*key))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("selected OAT request is missing {}", path.join(".")))
}

fn get_array<'a>(value: &'a Value, path: &[&str]) -> Result<&'a [Value], String> {
    path.iter()
        .try_fold(value, |value, key| value.get(*key))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("selected OAT request is missing {}", path.join(".")))
}

fn meaningful_step(step: &Value) -> bool {
    let event_content = step
        .get("tool_event")
        .and_then(Value::as_object)
        .is_some_and(|event| {
            event
                .values()
                .any(|value| value.as_str().is_some_and(|text| !text.trim().is_empty()))
        });
    event_content
        || step
            .get("assistant_output")
            .and_then(Value::as_str)
            .is_some_and(|text| !text.trim().is_empty())
}

fn push_boundary(text: &str, start: usize, boundaries: &mut Vec<(usize, usize)>) -> usize {
    let length = text.chars().count();
    boundaries.push((start, start.saturating_add(length.saturating_sub(1))));
    start.saturating_add(length)
}

fn failed_extraction_trace<'py>(
    py: Python<'py>,
    run_id: &str,
    original_step_ids: Vec<String>,
) -> PyResult<PreparedTrace<'py>> {
    let values = PyDict::new(py);
    values.set_item("id", run_id)?;
    Ok(PreparedTrace {
        values,
        run_id: run_id.to_owned(),
        original_step_ids,
        observed_step_ids: Vec::new(),
        extraction_status: "failed".into(),
        scorable: false,
    })
}

fn failed_target_from_request<'py>(py: Python<'py>, trace: &Value) -> PyResult<PreparedTrace<'py>> {
    let run_id = get_str(trace, &["run_id"]).map_err(pyo3::exceptions::PyValueError::new_err)?;
    let original_step_ids = get_array(trace, &["original_step_ids"])
        .map_err(pyo3::exceptions::PyValueError::new_err)?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("step ID must be text"))
        })
        .collect::<PyResult<Vec<_>>>()?;
    failed_extraction_trace(py, run_id, original_step_ids)
}

fn python_trace<'py>(
    py: Python<'py>,
    trace: &Value,
    model: &Bound<'py, PyAny>,
    tokenizer: &Bound<'py, PyAny>,
    extractor: &Bound<'py, PyAny>,
    config: &Bound<'py, PyModule>,
    allow_unscorable: bool,
) -> PyResult<PreparedTrace<'py>> {
    let run_id = get_str(trace, &["run_id"]).map_err(pyo3::exceptions::PyValueError::new_err)?;
    let question =
        get_str(trace, &["question"]).map_err(pyo3::exceptions::PyValueError::new_err)?;
    let original_step_ids = get_array(trace, &["original_step_ids"])
        .map_err(pyo3::exceptions::PyValueError::new_err)?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("step ID must be text"))
        })
        .collect::<PyResult<Vec<_>>>()?;
    let input_steps =
        get_array(trace, &["steps"]).map_err(pyo3::exceptions::PyValueError::new_err)?;
    let prefix = format!("Question: {question} Trajectory: ");
    let question_start = "Question: ".chars().count();
    let question_end = question_start
        .saturating_add(question.chars().count().saturating_sub(1))
        .max(question_start);
    let mut boundaries = vec![(question_start, question_end)];
    let mut body = String::new();
    let mut observed_step_ids = Vec::new();
    for step in input_steps.iter().filter(|step| meaningful_step(step)) {
        if !body.is_empty() {
            body.push('\n');
        }
        let start = prefix.chars().count().saturating_add(body.chars().count());
        let ordinal = observed_step_ids.len() + 1;
        let mut block = format!("Step {ordinal}:\n");
        if let Some(event) = step.get("tool_event").filter(|event| event.is_object()) {
            block.push_str("Tool event: ");
            block.push_str(&serde_json::to_string(event).unwrap_or_default());
            block.push('\n');
        }
        if let Some(output) = step.get("assistant_output").and_then(Value::as_str) {
            if !output.trim().is_empty() {
                block.push_str("Assistant output: ");
                block.push_str(output);
            }
        }
        let step_id = step
            .get("step_id")
            .and_then(Value::as_str)
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("step ID must be text"))?;
        let _ = push_boundary(&block, start, &mut boundaries);
        body.push_str(&block);
        observed_step_ids.push(step_id.to_owned());
    }
    let text = format!("{prefix}{body}");
    let bounds = PyList::new(py, &boundaries)?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("aggregation", "mean")?;
    kwargs.set_item("max_length", config.getattr("MAX_SEQ_LENGTH")?)?;
    let hidden = extractor.call((text, bounds, model, tokenizer), Some(&kwargs))?;
    if hidden.is_none() {
        if allow_unscorable {
            return failed_extraction_trace(py, run_id, original_step_ids);
        }
        return Err(pyo3::exceptions::PyValueError::new_err(
            "OAT hidden-state extraction could not map the question and any complete step",
        ));
    }
    let hidden = hidden;
    let shape = hidden.getattr("shape")?;
    let row_count = shape.get_item(0)?.extract::<usize>()?;
    if row_count == 0 && allow_unscorable {
        return failed_extraction_trace(py, run_id, original_step_ids);
    }
    if row_count == 0 || row_count > observed_step_ids.len().saturating_add(1) {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "OAT extractor returned an inconsistent step mapping",
        ));
    }
    let extracted_step_count = row_count.saturating_sub(1);
    if extracted_step_count == 0 && allow_unscorable {
        return failed_extraction_trace(py, run_id, original_step_ids);
    }
    let extraction_status = if extracted_step_count < observed_step_ids.len() {
        "truncated"
    } else {
        "complete"
    };
    let observed_step_ids = observed_step_ids[..extracted_step_count].to_vec();
    let slices = py.import("builtins")?.getattr("slice")?.call1((
        None::<usize>,
        None::<usize>,
        None::<usize>,
    ))?;
    let selected_layer = hidden.get_item((slices.clone(), -1, slices))?;
    let values = PyDict::new(py);
    values.set_item("id", run_id)?;
    values.set_item("hidden_states", selected_layer)?;
    let mut indices = vec![-1_i64];
    indices.extend((0..extracted_step_count).map(|index| index as i64));
    values.set_item("step_indices", indices)?;
    values.set_item("num_steps_original", original_step_ids.len())?;
    Ok(PreparedTrace {
        values,
        run_id: run_id.to_owned(),
        original_step_ids,
        observed_step_ids,
        extraction_status: extraction_status.into(),
        scorable: true,
    })
}

fn python_list<'py>(
    py: Python<'py>,
    traces: &[PreparedTrace<'py>],
) -> PyResult<Bound<'py, PyList>> {
    let values = traces
        .iter()
        .map(|trace| trace.values.clone())
        .collect::<Vec<_>>();
    PyList::new(py, &values)
}

fn prepare_split<'py>(
    py: Python<'py>,
    request: &Value,
    split: &str,
    model: &Bound<'py, PyAny>,
    tokenizer: &Bound<'py, PyAny>,
    extractor: &Bound<'py, PyAny>,
    config: &Bound<'py, PyModule>,
) -> PyResult<Vec<PreparedTrace<'py>>> {
    let traces =
        get_array(request, &["splits", split]).map_err(pyo3::exceptions::PyValueError::new_err)?;
    let mut prepared = Vec::with_capacity(traces.len());
    for trace in traces {
        let item = python_trace(py, trace, model, tokenizer, extractor, config, false)?;
        if item.observed_step_ids != item.original_step_ids || item.observed_step_ids.len() < 2 {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "OAT training split {split} needs at least two fully observed steps for {}",
                item.run_id
            )));
        }
        prepared.push(item);
    }
    Ok(prepared)
}

fn sha256_python(py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<String> {
    let pickle = py.import("pickle")?.getattr("dumps")?.call1((value,))?;
    let digest = py
        .import("hashlib")?
        .getattr("sha256")?
        .call1((pickle,))?
        .getattr("hexdigest")?
        .call0()?
        .extract::<String>()?;
    Ok(format!("sha256:{digest}"))
}

fn sha256_bytes(py: Python<'_>, bytes: &[u8]) -> PyResult<String> {
    let input = PyBytes::new(py, bytes);
    let digest = py
        .import("hashlib")?
        .getattr("sha256")?
        .call1((input,))?
        .getattr("hexdigest")?
        .call0()?
        .extract::<String>()?;
    Ok(format!("sha256:{digest}"))
}

fn model_fingerprint<'py>(
    py: Python<'py>,
    model: &Bound<'py, PyAny>,
    pca: &Bound<'py, PyAny>,
    normalization_mean: &Bound<'py, PyAny>,
    normalization_std: &Bound<'py, PyAny>,
    request: &Value,
) -> PyResult<String> {
    let torch = py.import("torch")?;
    let cpu_state = PyDict::new(py);
    let state = model.call_method0("state_dict")?;
    for item in state.call_method0("items")?.try_iter()? {
        let item = item?;
        let name = item.get_item(0)?.extract::<String>()?;
        let value = item.get_item(1)?.call_method1("cpu", ())?;
        cpu_state.set_item(name, value)?;
    }
    let bundle = PyDict::new(py);
    bundle.set_item("state_dict", cpu_state)?;
    bundle.set_item("pca_components", pca.getattr("components_")?)?;
    bundle.set_item("pca_mean", pca.getattr("mean_")?)?;
    bundle.set_item(
        "normalization_mean",
        normalization_mean.call_method1("cpu", ())?,
    )?;
    bundle.set_item(
        "normalization_std",
        normalization_std.call_method1("cpu", ())?,
    )?;
    bundle.set_item("oat_revision", OAT_REVISION)?;
    bundle.set_item(
        "proxy_model_revision",
        get_str(request, &["proxy_model_revision"]).unwrap_or(""),
    )?;
    bundle.set_item(
        "seed",
        request
            .get("seed")
            .and_then(Value::as_u64)
            .unwrap_or_default(),
    )?;
    bundle.set_item("latent_dim", 64)?;
    bundle.set_item("interpolation", "cubic")?;
    bundle.set_item("solver", "euler")?;
    bundle.set_item("control_gate", true)?;
    bundle.set_item("torch_version", torch.getattr("__version__")?)?;
    sha256_python(py, &bundle)
}

fn action_states<'py>(py: Python<'py>, trace: &PreparedTrace<'py>) -> PyResult<Bound<'py, PyAny>> {
    let latent = trace.values.get_item("latent_states")?.ok_or_else(|| {
        pyo3::exceptions::PyRuntimeError::new_err("OAT latent states are unavailable")
    })?;
    let slice = py.import("builtins")?.getattr("slice")?;
    let steps = slice.call1((1_usize, None::<usize>, None::<usize>))?;
    let dimensions = slice.call1((None::<usize>, None::<usize>, None::<usize>))?;
    latent.get_item((steps, dimensions))
}

fn representation_scores<'py>(
    py: Python<'py>,
    trace: &PreparedTrace<'py>,
    centroid: &Bound<'py, PyAny>,
    train: &Bound<'py, PyModule>,
    numpy: &Bound<'py, PyModule>,
) -> PyResult<Vec<f64>> {
    if !trace.scorable {
        return Ok(Vec::new());
    }
    let actions = action_states(py, trace)?;
    let difference = actions.call_method1("__sub__", (centroid,))?;
    let squared = difference.call_method1("__mul__", (difference.clone(),))?;
    let distances = squared.call_method1("sum", (1,))?.call_method0("tolist")?;
    let raw_scores = numpy.getattr("asarray")?.call1((distances,))?;
    let normalized = train.getattr("_normalize_scores")?.call1((raw_scores,))?;
    let normalized = normalized.call_method0("tolist")?.extract::<Vec<f64>>()?;
    if normalized.len() != trace.observed_step_ids.len()
        || normalized.iter().any(|score| !score.is_finite())
    {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "representation baseline score mapping is invalid for {}",
            trace.run_id
        )));
    }
    Ok(normalized)
}

fn train_success_centroid<'py>(
    training: &[PreparedTrace<'py>],
    calibration: &[PreparedTrace<'py>],
    targets: &[PreparedTrace<'py>],
    train: &Bound<'py, PyModule>,
    numpy: &Bound<'py, PyModule>,
    torch: &Bound<'py, PyModule>,
    request: &Value,
) -> PyResult<SimpleBaseline> {
    let py = train.py();
    let train_steps = training
        .iter()
        .map(|trace| action_states(py, trace))
        .collect::<PyResult<Vec<_>>>()?;
    let train_steps = PyList::new(py, &train_steps)?;
    let cat_kwargs = PyDict::new(py);
    cat_kwargs.set_item("dim", 0)?;
    let all_train_steps = torch
        .getattr("cat")?
        .call((train_steps,), Some(&cat_kwargs))?;
    let centroid = all_train_steps.call_method1("mean", (0,))?;
    let alpha = request
        .get("conformal_alpha")
        .and_then(Value::as_f64)
        .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("conformal_alpha is invalid"))?;

    let mut calibration_scores = Vec::new();
    for trace in calibration {
        calibration_scores.extend(representation_scores(py, trace, &centroid, train, numpy)?);
    }
    if calibration_scores.is_empty() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "representation baseline has no calibration step scores",
        ));
    }
    let calibration_array = numpy.getattr("asarray")?.call1((calibration_scores,))?;
    let threshold_kwargs = PyDict::new(py);
    threshold_kwargs.set_item("alpha", alpha)?;
    let threshold = train
        .getattr("conformal_quantile_threshold")?
        .call((calibration_array,), Some(&threshold_kwargs))?
        .extract::<f64>()?;
    if !threshold.is_finite() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "representation baseline calibration produced no finite threshold",
        ));
    }

    let scores = targets
        .iter()
        .map(|trace| {
            let values = representation_scores(py, trace, &centroid, train, numpy)?;
            let scored = trace
                .observed_step_ids
                .iter()
                .zip(values)
                .map(|(step_id, score)| {
                    json!({"step_id":step_id,"score":score,"selected":score > threshold})
                })
                .collect::<Vec<_>>();
            Ok(json!({
                "run_id": trace.run_id,
                "extraction_status": trace.extraction_status,
                "scored": scored,
            }))
        })
        .collect::<PyResult<Vec<_>>>()?;
    let identity = PyDict::new(py);
    identity.set_item("centroid", centroid.call_method1("cpu", ())?)?;
    identity.set_item("threshold", threshold)?;
    identity.set_item("conformal_alpha", alpha)?;
    identity.set_item(
        "corpus_revision",
        get_str(request, &["corpus_revision"]).unwrap_or(""),
    )?;
    identity.set_item(
        "proxy_model_revision",
        get_str(request, &["proxy_model_revision"]).unwrap_or(""),
    )?;
    let train_run_ids = request["splits"]["train"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|trace| trace.get("run_id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    identity.set_item("training_run_ids", train_run_ids)?;
    let calibration_run_ids = request["splits"]["calibration"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|trace| trace.get("run_id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    identity.set_item("calibration_run_ids", calibration_run_ids)?;
    let revision = sha256_python(py, &identity)?;
    Ok(SimpleBaseline {
        revision,
        threshold,
        targets: scores,
    })
}

fn score_target<'py>(
    py: Python<'py>,
    trace: &PreparedTrace<'py>,
    model: &Bound<'py, PyAny>,
    pipeline: &Bound<'py, PyModule>,
    train: &Bound<'py, PyModule>,
    device: &str,
    threshold: f64,
) -> PyResult<Value> {
    if !trace.scorable {
        return Ok(json!({
            "run_id": trace.run_id,
            "extraction_status": trace.extraction_status,
            "scored": [],
        }));
    }
    model.call_method0("eval")?;
    let z = trace.values.get_item("latent_states")?.ok_or_else(|| {
        pyo3::exceptions::PyRuntimeError::new_err("OAT latent states are unavailable")
    })?;
    let z = z.call_method1("to", (device,))?;
    let length = z.getattr("shape")?.get_item(0)?.extract::<usize>()?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("device", z.getattr("device")?)?;
    let time = pipeline
        .getattr("get_time_points")?
        .call((length,), Some(&kwargs))?;
    let torch = py.import("torch")?;
    let guard = torch.getattr("no_grad")?.call0()?;
    guard.call_method0("__enter__")?;
    let raw = model.getattr("anomaly_scores")?.call1((z, time))?;
    guard.call_method1("__exit__", (py.None(), py.None(), py.None()))?;
    let raw_scores = raw
        .call_method0("detach")?
        .call_method0("cpu")?
        .call_method0("tolist")?
        .extract::<Vec<f64>>()?;
    if raw_scores.len() != trace.observed_step_ids.len().saturating_add(1) {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "OAT score count does not match original step mapping for {}",
            trace.run_id
        )));
    }
    let np = py.import("numpy")?;
    let step_scores = np.getattr("asarray")?.call1((raw_scores[1..].to_vec(),))?;
    let normalized = train.getattr("_normalize_scores")?.call1((step_scores,))?;
    let normalized = normalized.call_method0("tolist")?.extract::<Vec<f64>>()?;
    if normalized.len() != trace.observed_step_ids.len()
        || normalized.iter().any(|score| !score.is_finite())
    {
        return Err(pyo3::exceptions::PyValueError::new_err(format!(
            "OAT score output is invalid for {}",
            trace.run_id
        )));
    }
    let scored = trace
        .observed_step_ids
        .iter()
        .zip(normalized)
        .map(|(step_id, score)| {
            json!({
                "step_id": step_id,
                "score": score,
                "selected": score > threshold,
            })
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "run_id":trace.run_id,
        "extraction_status":trace.extraction_status,
        "scored":scored,
    }))
}

fn run_python<'py>(
    py: Python<'py>,
    request: &Value,
    oat_root: &Path,
    proxy_model: &Path,
    device: &str,
) -> PyResult<Value> {
    let sys = py.import("sys")?;
    sys.setattr("dont_write_bytecode", true)?;
    sys.getattr("path")?
        .call_method1("insert", (0, oat_root.to_string_lossy().as_ref()))?;
    let started = Instant::now();
    let config = py.import("config")?;
    let data_pipeline = py.import("data_pipeline")?;
    let extractor_module = py.import("extract_states")?;
    let train = py.import("train")?;
    let extractor = extractor_module.getattr("extract_hidden_states_for_trajectory")?;
    let model_loader = extractor_module.getattr("load_model_and_tokenizer")?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("model_name", proxy_model.to_string_lossy().as_ref())?;
    kwargs.set_item("device", device)?;
    let loaded = model_loader.call((), Some(&kwargs))?;
    let model = loaded.get_item(0)?;
    let tokenizer = loaded.get_item(1)?;
    let model_load_ms = started.elapsed().as_secs_f64() * 1000.0;

    let extraction_started = Instant::now();
    let training = prepare_split(
        py, request, "train", &model, &tokenizer, &extractor, &config,
    )?;
    let selection = prepare_split(
        py,
        request,
        "model_selection",
        &model,
        &tokenizer,
        &extractor,
        &config,
    )?;
    let calibration = prepare_split(
        py,
        request,
        "calibration",
        &model,
        &tokenizer,
        &extractor,
        &config,
    )?;
    let targets = get_array(request, &["splits", "targets"])
        .map_err(pyo3::exceptions::PyValueError::new_err)?
        .iter()
        .map(|trace| {
            python_trace(py, trace, &model, &tokenizer, &extractor, &config, true)
                .or_else(|_| failed_target_from_request(py, trace))
        })
        .collect::<PyResult<Vec<_>>>()?;
    let extraction_ms = extraction_started.elapsed().as_secs_f64() * 1000.0;

    let preprocessing_started = Instant::now();
    let training_list = python_list(py, &training)?;
    let selection_list = python_list(py, &selection)?;
    let calibration_list = python_list(py, &calibration)?;
    let scorable_targets = targets
        .iter()
        .filter(|trace| trace.scorable)
        .cloned()
        .collect::<Vec<_>>();
    let target_list = python_list(py, &scorable_targets)?;
    let pca_kwargs = PyDict::new(py);
    pca_kwargs.set_item("n_components", 64)?;
    let pca = data_pipeline
        .getattr("fit_pca")?
        .call((training_list.clone(),), Some(&pca_kwargs))?;
    data_pipeline
        .getattr("apply_pca")?
        .call1((training_list.clone(), &pca))?;
    data_pipeline
        .getattr("apply_pca")?
        .call1((selection_list.clone(), &pca))?;
    data_pipeline
        .getattr("apply_pca")?
        .call1((calibration_list.clone(), &pca))?;
    data_pipeline
        .getattr("apply_pca")?
        .call1((target_list.clone(), &pca))?;
    let normalization = data_pipeline
        .getattr("compute_normalization_stats")?
        .call1((training_list.clone(),))?;
    let norm_mean = normalization.get_item(0)?;
    let norm_std = normalization.get_item(1)?;
    for list in [
        &training_list,
        &selection_list,
        &calibration_list,
        &target_list,
    ] {
        data_pipeline
            .getattr("normalize_trajectories")?
            .call1((list, &norm_mean, &norm_std))?;
    }
    let preprocessing_ms = preprocessing_started.elapsed().as_secs_f64() * 1000.0;

    let torch = py.import("torch")?;
    let numpy = py.import("numpy")?;
    let seed = request
        .get("seed")
        .and_then(Value::as_u64)
        .unwrap_or_default();
    torch.getattr("manual_seed")?.call1((seed,))?;
    py.import("random")?.getattr("seed")?.call1((seed,))?;
    py.import("numpy")?
        .getattr("random")?
        .getattr("seed")?
        .call1(((seed % (u32::MAX as u64)) as u32,))?;
    if device == "cuda" {
        if !torch
            .getattr("cuda")?
            .getattr("is_available")?
            .call0()?
            .extract::<bool>()?
        {
            return Err(pyo3::exceptions::PyRuntimeError::new_err(
                "CUDA was requested but is unavailable",
            ));
        }
        torch
            .getattr("cuda")?
            .getattr("manual_seed_all")?
            .call1((seed,))?;
    }

    let baseline_started = Instant::now();
    let simple_baseline = train_success_centroid(
        &training,
        &calibration,
        &targets,
        &train,
        &numpy,
        &torch,
        request,
    )?;
    let baseline_ms = baseline_started.elapsed().as_secs_f64() * 1000.0;

    let model = train.getattr("build_model")?.call1((64,))?;
    let train_kwargs = PyDict::new(py);
    train_kwargs.set_item("device", device)?;
    train_kwargs.set_item("epochs", config.getattr("EPOCHS")?)?;
    train_kwargs.set_item("patience", config.getattr("PATIENCE")?)?;
    let training_started = Instant::now();
    let trained = train
        .getattr("train_model")?
        .call((model, training_list, selection_list), Some(&train_kwargs))?;
    let model = trained.get_item(0)?;
    let history = trained.get_item(1)?;
    let training_ms = training_started.elapsed().as_secs_f64() * 1000.0;

    let calibration_started = Instant::now();
    let calibration_kwargs = PyDict::new(py);
    calibration_kwargs.set_item("device", device)?;
    let calibration_scores = train
        .getattr("collect_calibration_scores")?
        .call((model.clone(), calibration_list), Some(&calibration_kwargs))?;
    let alpha = request
        .get("conformal_alpha")
        .and_then(Value::as_f64)
        .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("conformal_alpha is invalid"))?;
    let threshold_kwargs = PyDict::new(py);
    threshold_kwargs.set_item("alpha", alpha)?;
    let threshold = train
        .getattr("conformal_quantile_threshold")?
        .call((calibration_scores,), Some(&threshold_kwargs))?
        .extract::<f64>()?;
    if !threshold.is_finite() {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "OAT calibration produced no finite threshold",
        ));
    }
    let calibration_ms = calibration_started.elapsed().as_secs_f64() * 1000.0;

    let model_revision = model_fingerprint(py, &model, &pca, &norm_mean, &norm_std, request)?;
    let scoring_started = Instant::now();
    let scores = targets
        .iter()
        .map(|trace| score_target(py, trace, &model, &data_pipeline, &train, device, threshold))
        .collect::<PyResult<Vec<_>>>()?;
    let scoring_ms = scoring_started.elapsed().as_secs_f64() * 1000.0;
    let calibration_material = json!({
        "model_revision": model_revision,
        "corpus_revision": request.get("corpus_revision"),
        "conformal_alpha": alpha,
        "threshold": threshold,
        "calibration_run_ids": request["splits"]["calibration"].as_array().into_iter().flatten().filter_map(|trace| trace["run_id"].as_str()).collect::<Vec<_>>(),
    });
    let calibration_revision = sha256_bytes(
        py,
        &serde_json::to_vec(&calibration_material).unwrap_or_default(),
    )?;
    let best_epoch = history.get_item("best_epoch")?.extract::<u64>()?;
    let model = json!({
        "revision": model_revision,
        "proxy_model_revision": get_str(request, &["proxy_model_revision"]).unwrap_or(""),
        "tokenizer_revision": get_str(request, &["tokenizer_revision"]).unwrap_or(""),
        "layer": -1,
        "aggregation": "mean",
        "latent_dim": 64,
        "interpolation": "cubic",
        "solver": "euler",
        "control_gate": true,
        "coral_alignment": false,
    });
    let calibration = json!({
        "revision": calibration_revision,
        "corpus_revision": request.get("corpus_revision"),
        "conformal_alpha": alpha,
        "threshold": threshold,
        "fallback_min_detections": 0,
        "score_normalization": "trajectory_median_mad",
        "coverage_claim": "not_established_for_dependent_steps",
    });
    Ok(json!({
        "schema": RESPONSE_SCHEMA,
        "status": "complete",
        "upstream_revision": OAT_REVISION,
        "model": model,
        "calibration": calibration,
        "training": {"best_epoch": best_epoch, "seed": seed},
        "timing": {
            "model_load_ms": model_load_ms,
            "extraction_ms": extraction_ms,
            "preprocessing_ms": preprocessing_ms,
            "baseline_ms": baseline_ms,
            "training_ms": training_ms,
            "calibration_ms": calibration_ms,
            "scoring_ms": scoring_ms,
        },
        "simple_representation": {
            "revision": simple_baseline.revision,
            "method": "train_success_centroid_l2",
            "threshold": simple_baseline.threshold,
            "fallback_min_detections": 0,
            "score_normalization": "trajectory_median_mad",
            "targets": simple_baseline.targets,
        },
        "targets": scores,
    }))
}

pub fn run_cli(args: &[String]) -> i32 {
    std::env::set_var("HF_HUB_OFFLINE", "1");
    std::env::set_var("TRANSFORMERS_OFFLINE", "1");
    std::env::set_var("HF_DATASETS_OFFLINE", "1");
    let options = match parse_options(args) {
        Ok(options) => options,
        Err(error) => {
            println!("{}", json!({"status":"failed","code":"invalid_arguments"}));
            eprintln!("agent-canon-python-provider oat-diagnose: {error}");
            return 2;
        }
    };
    let mut input = Vec::new();
    let stdin = std::io::stdin();
    if let Err(error) = stdin.lock().read_to_end(&mut input) {
        println!(
            "{}",
            json!({"status":"failed","code":"request_read_failed"})
        );
        eprintln!("agent-canon-python-provider oat-diagnose: {error}");
        return 2;
    }
    let request = match serde_json::from_slice::<Value>(&input) {
        Ok(request) if request["schema"] == REQUEST_SCHEMA => request,
        _ => {
            println!("{}", json!({"status":"failed","code":"invalid_request"}));
            return 2;
        }
    };
    let oat_root = match verify_oat_root(&options.oat_root) {
        Ok(root) => root,
        Err(_) => {
            println!("{}", json!({"status":"failed","code":"oat_pin_mismatch"}));
            return 2;
        }
    };
    let proxy_revision = get_str(&request, &["proxy_model_revision"]).unwrap_or("");
    let proxy_model = match verify_local_model(&options.proxy_model, proxy_revision) {
        Ok(model) => model,
        Err(_) => {
            println!(
                "{}",
                json!({"status":"unavailable","code":"local_model_missing"})
            );
            return 3;
        }
    };
    let cache_nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let module_cache = std::env::temp_dir().join(format!(
        "agent-canon-oat-modules-{}-{cache_nonce}",
        std::process::id()
    ));
    if fs::create_dir(&module_cache).is_err() {
        println!(
            "{}",
            json!({"status":"failed","code":"temporary_model_cache_unavailable"})
        );
        return 1;
    }
    std::env::set_var("HF_MODULES_CACHE", &module_cache);
    let result = Python::attach(|py| {
        let sys = py.import("sys")?;
        let stdout = sys.getattr("stdout")?;
        let sink = py.import("io")?.getattr("StringIO")?.call0()?;
        sys.setattr("stdout", &sink)?;
        let result = run_python(py, &request, &oat_root, &proxy_model, &options.device);
        sys.setattr("stdout", stdout)?;
        result
    });
    if fs::remove_dir_all(&module_cache).is_err() {
        println!(
            "{}",
            json!({"status":"failed","code":"temporary_model_cache_cleanup_failed"})
        );
        return 1;
    }
    match result {
        Ok(value) => {
            println!("{}", value);
            0
        }
        Err(error) => {
            let unavailable = Python::attach(|py| {
                error.is_instance_of::<pyo3::exceptions::PyModuleNotFoundError>(py)
                    || error.is_instance_of::<pyo3::exceptions::PyImportError>(py)
            });
            if unavailable {
                println!(
                    "{}",
                    json!({"status":"unavailable","code":"oat_dependency_missing"})
                );
                3
            } else {
                println!(
                    "{}",
                    json!({"status":"failed","code":"oat_execution_failed"})
                );
                1
            }
        }
    }
}
