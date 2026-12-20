use super::model_profiles::{check_role_views, ModelProfileRegistry};
use super::{read_toml, Configs, Finding};
use serde_json::Value;
use std::path::Path;

pub(super) fn evaluate(root: &Path, configs: &Configs) -> Result<Vec<Finding>, String> {
    let mut findings = parent_settings(root)?;
    let registry = match ModelProfileRegistry::load(root) {
        Ok(registry) => registry,
        Err(_) => {
            findings.push(Finding::new(
                "model-settings",
                "agents/model_profiles.toml",
                "registry-unreadable",
            ));
            return Ok(findings);
        }
    };
    if !registry.role_ids().eq(configs.keys()) {
        findings.push(Finding::new(
            "generated-view",
            "agents_config",
            "role-view-binding-set-mismatch",
        ));
    }
    if let Err(error) = check_role_views(&registry, root, "consumer-static") {
        findings.push(Finding::new(
            "generated-view",
            "agents/agents_config.json",
            error,
        ));
    }
    for (id, config) in configs {
        for key in ["flex", "service_tier", "tier"] {
            if config.get(key).is_some() {
                findings.push(Finding::new(
                    "schema",
                    id,
                    format!("unsupported-profile-key-{key}"),
                ));
            }
        }
        for field in ["name", "description", "developer_instructions"] {
            if config
                .get(field)
                .and_then(Value::as_str)
                .is_none_or(|value| value.trim().is_empty())
            {
                findings.push(Finding::new("schema", id, format!("missing-{field}")));
            }
        }
        if config.get("name") != config.get("__stem") {
            findings.push(Finding::new("schema", id, "name-file-stem-mismatch"));
        }
        let model = config.get("model").and_then(Value::as_str).unwrap_or("");
        let effort = config
            .get("model_reasoning_effort")
            .and_then(Value::as_str)
            .unwrap_or("");
        if model.is_empty() {
            findings.push(Finding::new("model-settings", id, "missing-model"));
        } else if ["gpt-5.2", "gpt-5.3-codex"].contains(&model) {
            findings.push(Finding::new(
                "model-settings",
                id,
                format!("deprecated-model-{model}"),
            ));
        }
        let profile = match registry.profile_for_role(id) {
            Ok(profile) => profile,
            Err(_) => {
                findings.push(Finding::new(
                    "profile-attribution",
                    id,
                    "unknown-role-binding",
                ));
                continue;
            }
        };
        if model != profile.model {
            findings.push(Finding::new(
                "model-settings",
                id,
                format!("expected-model-{}", profile.model),
            ));
        }
        if effort != profile.reasoning_effort {
            findings.push(Finding::new(
                "model-settings",
                id,
                format!("expected-{}-reasoning", profile.reasoning_effort),
            ));
        }
        for field in ["sandbox_mode", "approval_policy"] {
            if config.get(field).is_some() {
                findings.push(Finding::new(
                    "behavior",
                    id,
                    format!("ignored-role-permission-setting-{field}"),
                ));
            }
        }
    }
    Ok(findings)
}

fn parent_settings(root: &Path) -> Result<Vec<Finding>, String> {
    let path = root.join(".codex/config.toml");
    if !path.is_file() {
        return Ok(vec![Finding::new(
            "model-settings",
            ".codex/config.toml",
            "missing-config",
        )]);
    }
    let config = read_toml(&path)?;
    let mut findings = Vec::new();
    if config.get("agent_model_policy").is_some() {
        findings.push(Finding::new(
            "model-settings",
            ".codex/config.toml",
            "legacy-agent-model-policy",
        ));
    }
    let registry = match ModelProfileRegistry::load(root) {
        Ok(registry) => registry,
        Err(_) => {
            return Ok(vec![Finding::new(
                "model-settings",
                "agents/model_profiles.toml",
                "registry-unreadable",
            )])
        }
    };
    let (parent, review) = match (
        registry.by_profile("sol_parent_high"),
        registry.by_profile("luna_reasoning_high"),
    ) {
        (Ok(parent), Ok(review)) => (parent, review),
        _ => {
            return Ok(vec![Finding::new(
                "model-settings",
                "agents/model_profiles.toml",
                "registry-unreadable",
            )])
        }
    };
    for (key, expected) in [
        ("model", parent.model.as_str()),
        ("model_reasoning_effort", parent.reasoning_effort.as_str()),
        ("review_model", review.model.as_str()),
    ] {
        if config.get(key).and_then(Value::as_str) != Some(expected) {
            findings.push(Finding::new(
                "model-settings",
                ".codex/config.toml",
                format!("expected-{key}-{expected}"),
            ));
        }
    }
    for key in ["service_tier", "flex", "tier"] {
        if config.get(key).is_some() {
            findings.push(Finding::new(
                "model-settings",
                ".codex/config.toml",
                format!("unsupported-profile-key-{key}"),
            ));
        }
    }
    Ok(findings)
}

#[cfg(test)]
mod reasoning_effort_tests {
    use super::{evaluate, Path};
    use crate::codex_agent_role_eval::{load_configs, model_profiles::run_role_view_operation};
    use serde_json::Value;
    use std::fs;

    #[test]
    fn alignment_checks_registry_drift_not_runtime_capabilities() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path();
        fs::create_dir_all(root.join(".codex/agents")).unwrap();
        fs::create_dir_all(root.join("agents")).unwrap();
        for file in [".codex/config.toml", "agents/agents_config.json"] {
            fs::copy(source.join(file), root.join(file)).unwrap();
        }
        let registry = "agents/model_profiles.toml";
        let mut registry_doc = fs::read_to_string(source.join(registry))
            .unwrap()
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        let expected = "future_reasoning_mode";
        let profile_id = registry_doc["role_profile_bindings"]["astra_persistent"]
            .as_str()
            .unwrap()
            .to_owned();
        let profile = registry_doc["model_profiles"]
            .as_array_of_tables_mut()
            .unwrap()
            .iter_mut()
            .find(|profile| {
                profile.get("id").and_then(toml_edit::Item::as_str) == Some(profile_id.as_str())
            })
            .unwrap();
        profile["model"] = toml_edit::value("fixture-model");
        profile["reasoning_effort"] = toml_edit::value(expected);
        fs::write(root.join(registry), registry_doc.to_string()).unwrap();
        assert_eq!(run_role_view_operation(root, "consumer-static", true), 0);

        let mut configs = load_configs(root).unwrap();
        assert_eq!(configs["astra_persistent"]["model"], "fixture-model");
        assert_eq!(
            configs["astra_persistent"]["model_reasoning_effort"],
            expected
        );
        let findings = evaluate(root, &configs).unwrap();
        assert!(findings.is_empty(), "{findings:?}");

        configs.get_mut("astra_persistent").unwrap()["model_reasoning_effort"] =
            Value::String("high".to_owned());
        let findings = evaluate(root, &configs).unwrap();
        assert!(findings.iter().any(|finding| {
            finding.target == "astra_persistent"
                && finding.detail == format!("expected-{expected}-reasoning")
        }));
    }
}
