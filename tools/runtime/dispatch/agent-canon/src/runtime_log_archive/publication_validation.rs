//! Validation of archived runtime publication observations and receipts.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

const RUNTIME_OBSERVATION_SCHEMA: &str =
    "agent_canon.runtime_event.publication_outcome_observation.v1";
const RUNTIME_RECEIPT_SCHEMA: &str = "agent_canon.runtime_event.publication_outcome_receipt.v1";
#[derive(Debug)]
enum ValidationError {
    Validation(String),
    RuntimeBoundary { reason: String, detail: String },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Validation(value) => formatter.write_str(value),
            Self::RuntimeBoundary { reason, detail } => {
                write!(formatter, "{reason}: {detail}")
            }
        }
    }
}

fn sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn required_string(object: &Map<String, Value>, field: &str) -> Result<String, ValidationError> {
    object
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            ValidationError::Validation(format!("runtime evidence field {field} is missing"))
        })
}

fn runtime_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn runtime_relative_path(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('/')
        && !value.contains('\\')
        && !value.split('/').any(|part| matches!(part, "" | "." | ".."))
}

fn runtime_object<'a>(
    value: &'a Value,
    name: &str,
    keys: &[&str],
) -> Result<&'a Map<String, Value>, ValidationError> {
    let object = value.as_object().ok_or_else(|| {
        ValidationError::Validation(format!("runtime evidence {name} is not an object"))
    })?;
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err(ValidationError::Validation(format!(
            "runtime evidence {name} fields mismatch"
        )));
    }
    Ok(object)
}

fn runtime_ordered_object(
    output: &mut String,
    object: &Map<String, Value>,
    keys: &[&str],
    nested: fn(&mut String, &str, &Value) -> Result<(), ValidationError>,
) -> Result<(), ValidationError> {
    output.push('{');
    for (index, key) in keys.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        output.push_str(&serde_json::to_string(key).unwrap_or_default());
        output.push(':');
        let value = object.get(*key).ok_or_else(|| {
            ValidationError::Validation(format!("runtime evidence {key} is missing"))
        })?;
        nested(output, key, value)?;
    }
    output.push('}');
    Ok(())
}

fn runtime_identity_value(
    output: &mut String,
    _key: &str,
    value: &Value,
) -> Result<(), ValidationError> {
    output.push_str(
        &serde_json::to_string(value)
            .map_err(|error| ValidationError::Validation(error.to_string()))?,
    );
    Ok(())
}

fn runtime_boundary(reason: &str, detail: impl Into<String>) -> ValidationError {
    ValidationError::RuntimeBoundary {
        reason: reason.to_string(),
        detail: detail.into(),
    }
}

fn observation_nested_value(
    output: &mut String,
    key: &str,
    value: &Value,
) -> Result<(), ValidationError> {
    if key == "evidence" {
        let keys = [
            "source",
            "causal_gap",
            "target_presence",
            "rename_status",
            "target_directory_fsync_status",
            "readback_status",
            "readback_sha256",
        ];
        let object = runtime_object(value, "publication observation evidence", &keys)?;
        return runtime_ordered_object(output, object, &keys, runtime_identity_value);
    }
    runtime_identity_value(output, key, value)
}

fn observation_canonical_bytes(value: &Value, zero_hash: bool) -> Result<Vec<u8>, ValidationError> {
    let mut normalized = value.clone();
    if zero_hash {
        normalized
            .as_object_mut()
            .ok_or_else(|| {
                runtime_boundary("runtime_receipt_invalid", "observation is not an object")
            })?
            .insert(
                "observation_sha256".to_string(),
                Value::String("0".repeat(64)),
            );
    }
    let keys = [
        "schema",
        "attempt_id",
        "artifact_path",
        "artifact_sha256",
        "materialization_id",
        "sequence",
        "prior_observation_sha256",
        "outcome",
        "evidence",
        "observation_sha256",
    ];
    let object = runtime_object(&normalized, "publication observation", &keys)?;
    let mut output = String::new();
    runtime_ordered_object(&mut output, object, &keys, observation_nested_value)?;
    output.push('\n');
    Ok(output.into_bytes())
}

fn validate_observation(value: &Value) -> Result<(), ValidationError> {
    let invalid = |detail: &str| runtime_boundary("runtime_receipt_invalid", detail);
    let keys = [
        "schema",
        "attempt_id",
        "artifact_path",
        "artifact_sha256",
        "materialization_id",
        "sequence",
        "prior_observation_sha256",
        "outcome",
        "evidence",
        "observation_sha256",
    ];
    let observation = runtime_object(value, "publication observation", &keys)
        .map_err(|error| invalid(&error.to_string()))?;
    let evidence_keys = [
        "source",
        "causal_gap",
        "target_presence",
        "rename_status",
        "target_directory_fsync_status",
        "readback_status",
        "readback_sha256",
    ];
    let evidence = runtime_object(
        observation.get("evidence").unwrap_or(&Value::Null),
        "publication observation evidence",
        &evidence_keys,
    )
    .map_err(|error| invalid(&error.to_string()))?;
    let attempt_id = required_string(observation, "attempt_id")?;
    let artifact_path = required_string(observation, "artifact_path")?;
    let artifact_sha256 = required_string(observation, "artifact_sha256")?;
    let materialization_id = required_string(observation, "materialization_id")?;
    let observation_sha256 = required_string(observation, "observation_sha256")?;
    let sequence = observation
        .get("sequence")
        .and_then(Value::as_u64)
        .filter(|value| matches!(*value, 1 | 2))
        .ok_or_else(|| invalid("observation sequence is invalid"))?;
    let prior = observation
        .get("prior_observation_sha256")
        .unwrap_or(&Value::Null);
    let source = evidence.get("source").and_then(Value::as_str);
    let causal_gap = evidence.get("causal_gap").and_then(Value::as_bool);
    let readback_status = evidence.get("readback_status").and_then(Value::as_str);
    let readback_sha = evidence.get("readback_sha256").unwrap_or(&Value::Null);
    if observation.get("schema").and_then(Value::as_str) != Some(RUNTIME_OBSERVATION_SCHEMA)
        || !runtime_hex(&attempt_id, 64)
        || !runtime_relative_path(&artifact_path)
        || !runtime_hex(&artifact_sha256, 64)
        || !runtime_hex(&materialization_id, 64)
        || !runtime_hex(&observation_sha256, 64)
        || (sequence == 1 && !prior.is_null())
        || (sequence == 2
            && !prior
                .as_str()
                .map(|value| runtime_hex(value, 64))
                .unwrap_or(false))
        || !matches!(
            observation.get("outcome").and_then(Value::as_str),
            Some("committed" | "uncertain")
        )
        || !matches!(source, Some("publish" | "recovery"))
        || causal_gap.is_none()
        || evidence.get("target_presence").and_then(Value::as_str) != Some("present")
        || !matches!(
            evidence
                .get("target_directory_fsync_status")
                .and_then(Value::as_str),
            Some("succeeded" | "failed" | "unknown")
        )
        || !matches!(readback_status, Some("verified" | "failed" | "mismatch"))
        || (readback_status == Some("failed") && !readback_sha.is_null())
        || (readback_status != Some("failed")
            && !readback_sha
                .as_str()
                .map(|value| runtime_hex(value, 64))
                .unwrap_or(false))
        || (source == Some("publish")
            && (causal_gap != Some(false)
                || evidence.get("rename_status").and_then(Value::as_str) != Some("completed")))
        || (source == Some("recovery")
            && evidence.get("rename_status").and_then(Value::as_str) != Some("recovered_present"))
        || (causal_gap == Some(true) && (source != Some("recovery") || sequence != 1))
    {
        return Err(invalid("observation values are invalid"));
    }
    if sha256(&observation_canonical_bytes(value, true)?) != observation_sha256 {
        return Err(invalid("observation hash is invalid"));
    }
    Ok(())
}

fn receipt_nested_value(
    output: &mut String,
    key: &str,
    value: &Value,
) -> Result<(), ValidationError> {
    if key == "observation" {
        let bytes = observation_canonical_bytes(value, false)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|error| runtime_boundary("runtime_receipt_invalid", error.to_string()))?;
        output.push_str(text.trim_end_matches('\n'));
        return Ok(());
    }
    runtime_identity_value(output, key, value)
}

fn receipt_canonical_bytes(value: &Value, zero_hash: bool) -> Result<Vec<u8>, ValidationError> {
    let mut normalized = value.clone();
    if zero_hash {
        normalized
            .as_object_mut()
            .ok_or_else(|| runtime_boundary("runtime_receipt_invalid", "receipt is not an object"))?
            .insert("receipt_sha256".to_string(), Value::String("0".repeat(64)));
    }
    let keys = [
        "schema",
        "attempt_id",
        "artifact_path",
        "artifact_sha256",
        "materialization_id",
        "sequence",
        "prior_receipt_sha256",
        "observation",
        "receipt_sha256",
    ];
    let object = runtime_object(&normalized, "publication receipt", &keys)?;
    let mut output = String::new();
    runtime_ordered_object(&mut output, object, &keys, receipt_nested_value)?;
    output.push('\n');
    Ok(output.into_bytes())
}

fn validate_receipt(value: &Value, raw: &[u8]) -> Result<(), ValidationError> {
    let invalid = |detail: &str| runtime_boundary("runtime_receipt_invalid", detail);
    let keys = [
        "schema",
        "attempt_id",
        "artifact_path",
        "artifact_sha256",
        "materialization_id",
        "sequence",
        "prior_receipt_sha256",
        "observation",
        "receipt_sha256",
    ];
    let receipt = runtime_object(value, "publication receipt", &keys)
        .map_err(|error| invalid(&error.to_string()))?;
    let observation = receipt.get("observation").unwrap_or(&Value::Null);
    validate_observation(observation)?;
    let sequence = receipt
        .get("sequence")
        .and_then(Value::as_u64)
        .filter(|value| matches!(*value, 1 | 2))
        .ok_or_else(|| invalid("receipt sequence is invalid"))?;
    let prior = receipt.get("prior_receipt_sha256").unwrap_or(&Value::Null);
    let receipt_sha256 = required_string(receipt, "receipt_sha256")?;
    if receipt.get("schema").and_then(Value::as_str) != Some(RUNTIME_RECEIPT_SCHEMA)
        || !runtime_hex(&required_string(receipt, "attempt_id")?, 64)
        || !runtime_relative_path(&required_string(receipt, "artifact_path")?)
        || !runtime_hex(&required_string(receipt, "artifact_sha256")?, 64)
        || !runtime_hex(&required_string(receipt, "materialization_id")?, 64)
        || !runtime_hex(&receipt_sha256, 64)
        || (sequence == 1 && !prior.is_null())
        || (sequence == 2
            && !prior
                .as_str()
                .map(|value| runtime_hex(value, 64))
                .unwrap_or(false))
        || [
            "attempt_id",
            "artifact_path",
            "artifact_sha256",
            "materialization_id",
            "sequence",
        ]
        .iter()
        .any(|field| receipt.get(*field) != observation.get(*field))
        || sha256(&receipt_canonical_bytes(value, true)?) != receipt_sha256
        || receipt_canonical_bytes(value, false)? != raw
    {
        return Err(invalid(
            "receipt values, hash, or canonical bytes are invalid",
        ));
    }
    Ok(())
}

pub(crate) fn validate_runtime_publication_receipt(raw: &[u8]) -> Result<Value, String> {
    let value = serde_json::from_slice(raw)
        .map_err(|error| format!("runtime publication receipt JSON: {error}"))?;
    validate_receipt(&value, raw).map_err(|error| error.to_string())?;
    Ok(value)
}

pub(crate) fn validate_runtime_publication_observation(raw: &[u8]) -> Result<Value, String> {
    let value = serde_json::from_slice(raw)
        .map_err(|error| format!("runtime publication observation JSON: {error}"))?;
    validate_observation(&value).map_err(|error| error.to_string())?;
    if observation_canonical_bytes(&value, false).map_err(|error| error.to_string())? != raw {
        return Err("runtime publication observation canonical bytes differ".to_owned());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn observation() -> Value {
        let mut value = json!({
            "schema": RUNTIME_OBSERVATION_SCHEMA,
            "attempt_id": "a".repeat(64),
            "artifact_path": "reports/agents/example/event.json",
            "artifact_sha256": "b".repeat(64),
            "materialization_id": "c".repeat(64),
            "sequence": 1,
            "prior_observation_sha256": null,
            "outcome": "committed",
            "evidence": {
                "source": "publish",
                "causal_gap": false,
                "target_presence": "present",
                "rename_status": "completed",
                "target_directory_fsync_status": "succeeded",
                "readback_status": "verified",
                "readback_sha256": "b".repeat(64)
            },
            "observation_sha256": "0".repeat(64)
        });
        value["observation_sha256"] =
            json!(sha256(&observation_canonical_bytes(&value, true).unwrap()));
        value
    }

    #[test]
    fn archive_receipt_validator_keeps_canonical_bytes_and_identity_checks() {
        let observation = observation();
        let raw = observation_canonical_bytes(&observation, false).unwrap();
        assert_eq!(
            validate_runtime_publication_observation(&raw).unwrap(),
            observation
        );
        let mut receipt = json!({
            "schema": RUNTIME_RECEIPT_SCHEMA,
            "attempt_id": observation["attempt_id"],
            "artifact_path": observation["artifact_path"],
            "artifact_sha256": observation["artifact_sha256"],
            "materialization_id": observation["materialization_id"],
            "sequence": 1,
            "prior_receipt_sha256": null,
            "observation": observation,
            "receipt_sha256": "0".repeat(64)
        });
        receipt["receipt_sha256"] =
            json!(sha256(&receipt_canonical_bytes(&receipt, true).unwrap()));
        let raw = receipt_canonical_bytes(&receipt, false).unwrap();
        assert_eq!(validate_runtime_publication_receipt(&raw).unwrap(), receipt);
        assert!(validate_runtime_publication_receipt(&raw[..raw.len() - 1]).is_err());
        receipt["artifact_path"] = json!("../outside.json");
        receipt["receipt_sha256"] =
            json!(sha256(&receipt_canonical_bytes(&receipt, true).unwrap()));
        assert!(validate_runtime_publication_receipt(
            &receipt_canonical_bytes(&receipt, false).unwrap()
        )
        .is_err());
    }
}
