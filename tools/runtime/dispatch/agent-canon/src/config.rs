// @dependency-start
// contract implementation
// responsibility Merges context defaults and the installed RTK hook into personal Codex TOML.
// upstream implementation ../../../../../.codex/config.toml owns the context default values
// downstream implementation ../../../../../bootstrap/host/lifecycle/entrypoint.sh owns the stdin, temporary-file, and replacement transaction
// @dependency-end

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

use toml_edit::{value as toml_value, DocumentMut, Item};

const CONTEXT_WINDOW_KEY: &str = "model_context_window";
const AUTO_COMPACT_KEY: &str = "model_auto_compact_token_limit";
const PREVIOUS_GUIDANCE: &str = "Map the full request before narrowing scope. Select installed skills by intent, using agent-orchestration when ownership is unclear. Reuse existing paths. Trace failures to their cause, revisit assumptions when evidence falls short, and finish the requested work. Explain decisions from facts and reasons.";
const GUIDANCE: &str = "Select installed skills by intent, using agent-orchestration when ownership is unclear. Trace failures to their cause and resume the requested work. Explain decisions from facts and reasons.";

fn root_integer(document: &DocumentMut, key: &str) -> Option<i64> {
    document.get(key).and_then(Item::as_integer)
}

fn set_root_integer(document: &mut DocumentMut, key: &str, number: i64) {
    if let Some(item) = document.get_mut(key) {
        let decor = item.as_value().map(|current| current.decor().clone());
        *item = toml_value(number);
        if let (Some(decor), Some(updated)) = (decor, item.as_value_mut()) {
            *updated.decor_mut() = decor;
        }
    } else {
        document.insert(key, toml_value(number));
    }
}

fn apply_context_defaults(
    personal: &str,
    canonical: &str,
    marketplace: Option<&String>,
) -> Result<String, &'static str> {
    let defaults = canonical
        .parse::<DocumentMut>()
        .map_err(|_| "canonical Codex config is invalid")?;
    let context_window = root_integer(&defaults, CONTEXT_WINDOW_KEY)
        .ok_or("canonical Codex context defaults are missing or invalid")?;
    let auto_compact = root_integer(&defaults, AUTO_COMPACT_KEY)
        .ok_or("canonical Codex context defaults are missing or invalid")?;
    let mut personal = personal
        .parse::<DocumentMut>()
        .map_err(|_| "personal Codex config is invalid")?;
    set_root_integer(&mut personal, CONTEXT_WINDOW_KEY, context_window);
    set_root_integer(&mut personal, AUTO_COMPACT_KEY, auto_compact);
    personal
        .as_table_mut()
        .entry("project_doc_fallback_filenames")
        .or_insert_with(|| {
            let mut files = toml_edit::Array::new();
            files.push("ROOT_AGENTS.md");
            toml_value(files)
        });
    let policy = personal
        .entry("shell_environment_policy")
        .or_insert_with(|| Item::Table(toml_edit::Table::new()));
    if let Some(policy) = policy.as_table_like_mut() {
        let vars = policy
            .entry("set")
            .or_insert_with(|| toml_value(toml_edit::InlineTable::new()));
        if let Some(vars) = vars.as_table_like_mut() {
            vars.entry("OCR_NO_UPDATE").or_insert(toml_value("1"));
        }
    }
    if let Some(source) = marketplace {
        let market = personal
            .get_mut("marketplaces")
            .and_then(|m| m.get_mut("agent-canon-user-bundle"))
            .ok_or("missing AgentCanon marketplace")?;
        market["source"] = toml_value(source);
    }
    Ok(personal.to_string())
}

// Codex hooks/list for RTK 1.3.0's standard Bash declaration. A different
// command or group must never inherit trust from the current array position.
const RTK_HASH: &str = "sha256:be6c6fcb2978ea348dd05101efed0afcf00efcbfb5d7e78949108142c875a77d";

fn apply_rtk(input: &str, home: &str) -> Result<String, &'static str> {
    let (hooks, personal) = input.split_once('\0').ok_or("missing RTK hook input")?;
    let hooks: serde_json::Value = serde_json::from_str(hooks).map_err(|_| "invalid hooks JSON")?;
    let groups = hooks["hooks"]["PreToolUse"]
        .as_array()
        .ok_or("missing PreToolUse")?;
    let expected = serde_json::json!({"type":"command","command":"rtk hook codex"});
    let (group, index) = groups
        .iter()
        .enumerate()
        .find_map(|(group, item)| {
            if item["matcher"] != "Bash" || item.as_object()?.len() != 2 {
                return None;
            }
            item["hooks"]
                .as_array()?
                .iter()
                .position(|hook| hook == &expected)
                .map(|i| (group, i))
        })
        .ok_or("standard RTK Bash hook missing")?;
    let mut doc = personal
        .parse::<DocumentMut>()
        .map_err(|_| "invalid personal TOML")?;
    let key = format!("{home}/.codex/hooks.json:pre_tool_use:{group}:{index}");
    let table = || Item::Table(toml_edit::Table::new());
    let mut state = doc.as_table_mut();
    for part in ["hooks", "state", &key] {
        state = state
            .entry(part)
            .or_insert_with(table)
            .as_table_mut()
            .ok_or("invalid hook state")?;
    }
    if state.get("enabled").and_then(Item::as_bool) == Some(false)
        || state
            .get("trusted_hash")
            .is_some_and(|v| v.as_str() != Some(RTK_HASH))
    {
        return Ok(personal.to_owned());
    }
    state.entry("trusted_hash").or_insert(toml_value(RTK_HASH));
    let sandbox = doc
        .entry("sandbox_workspace_write")
        .or_insert_with(table)
        .as_table_mut()
        .ok_or("invalid sandbox settings")?;
    let roots = sandbox
        .entry("writable_roots")
        .or_insert(toml_value(toml_edit::Array::new()))
        .as_array_mut()
        .ok_or("invalid writable_roots")?;
    let history = format!("{home}/.local/share/rtk");
    if !roots.iter().any(|v| v.as_str() == Some(history.as_str())) {
        roots.push(history);
    }
    Ok(doc.to_string())
}

fn guidance(config: &str, source: Option<&str>) -> Result<String, &'static str> {
    const OWNER: &str = " # AgentCanon";
    let mut doc = config
        .parse::<DocumentMut>()
        .map_err(|_| "invalid personal TOML")?;
    let key = "developer_instructions";
    if let Some(value) = doc.get(key).and_then(Item::as_value) {
        let owned = value.as_str().is_some_and(|v| v.starts_with(GUIDANCE))
            && value.decor().suffix().and_then(|s| s.as_str()) == Some(OWNER);
        if !owned && !matches!(value.as_str(), Some(GUIDANCE | PREVIOUS_GUIDANCE)) {
            return Ok(config.to_owned());
        }
    }
    if let Some(source) = source {
        let root = Path::new(source)
            .parent()
            .and_then(Path::parent)
            .ok_or("missing source root")?;
        let base = fs::read_to_string(root.join("ROOT_AGENTS.md"))
            .map_err(|_| "missing shared guidance")?;
        let common = base
            .split_once("<!-- common-start -->")
            .and_then(|(_, rest)| rest.split_once("<!-- common-end -->"))
            .ok_or("missing common section")?
            .0
            .trim();
        let mut value = toml_edit::Value::from(format!("{GUIDANCE}\n{common}"));
        value.decor_mut().set_suffix(OWNER);
        doc[key] = Item::Value(value);
    } else {
        doc.remove(key);
    }
    Ok(doc.to_string())
}

pub fn run(args: &[String]) -> i32 {
    let mut personal = String::new();
    if io::stdin().read_to_string(&mut personal).is_err() {
        eprintln!("codex-config: personal config could not be read");
        return 2;
    }
    let result = match args {
        [flag,path,rest @ ..] if flag == "--source-config" && rest.len() <= 1 => fs::read_to_string(path)
            .map_err(|_| "canonical config could not be read")
            .and_then(|canonical| apply_context_defaults(&personal, &canonical, rest.first()))
            .and_then(|updated| guidance(&updated, Some(path))),
        [flag] if flag == "--remove-guidance" => guidance(&personal, None),
        [flag,path] if flag == "--rtk-home" && Path::new(path).is_absolute() => {
            apply_rtk(&personal, path)
        }
        _ => Err("expected --source-config PATH [HOOK_MARKETPLACE], --remove-guidance or --rtk-home HOME"),
    };
    let updated = match result {
        Ok(updated) => updated,
        Err(error) => {
            eprintln!("codex-config: {error}");
            return 2;
        }
    };
    if io::stdout().write_all(updated.as_bytes()).is_err() {
        eprintln!("codex-config: updated config could not be written");
        return 2;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANONICAL: &str =
        "model_context_window = 1050000\nmodel_auto_compact_token_limit = 900000\n";

    #[test]
    fn updates_only_root_context_values_and_preserves_multiline_provider_data() {
        let personal = r#"
"model_context_window" = 1000000 # user value
model_auto_compact_token_limit = 700000
provider_notes = """
[this.is.not.a.table]
model_context_window = 17
"""

[profiles."other"]
model_auto_compact_token_limit = 123
provider = "private-provider"
"#;
        let updated = apply_context_defaults(personal, CANONICAL, None).expect("valid TOML");
        let original = personal.parse::<DocumentMut>().expect("valid TOML");
        let result = updated.parse::<DocumentMut>().expect("valid TOML output");

        assert_eq!(root_integer(&result, CONTEXT_WINDOW_KEY), Some(1_050_000));
        assert_eq!(root_integer(&result, AUTO_COMPACT_KEY), Some(900_000));
        assert_eq!(
            result["provider_notes"].as_str(),
            original["provider_notes"].as_str()
        );
        assert_eq!(
            result["profiles"]["other"][AUTO_COMPACT_KEY].as_integer(),
            Some(123)
        );
        assert_eq!(
            result["profiles"]["other"]["provider"].as_str(),
            Some("private-provider")
        );
    }

    #[test]
    fn applying_context_defaults_is_idempotent() {
        let personal = "approval_policy = 'on-request'\n";
        let once = apply_context_defaults(personal, CANONICAL, None).expect("valid TOML");
        let twice = apply_context_defaults(&once, CANONICAL, None).expect("valid TOML");
        assert_eq!(once, twice);
    }

    #[test]
    fn replaces_wrong_typed_root_settings_and_keeps_their_comments() {
        let personal = "model_context_window = 'old' # context comment\nmodel_auto_compact_token_limit = false # compact comment\n";
        let updated = apply_context_defaults(personal, CANONICAL, None).expect("valid TOML");
        let result = updated.parse::<DocumentMut>().expect("valid TOML output");

        assert_eq!(root_integer(&result, CONTEXT_WINDOW_KEY), Some(1_050_000));
        assert_eq!(root_integer(&result, AUTO_COMPACT_KEY), Some(900_000));
        assert!(updated.contains("# context comment"));
        assert!(updated.contains("# compact comment"));
    }

    #[test]
    fn malformed_inputs_fail_without_returning_config_contents() {
        let personal = "private = 'do not echo'\n[broken\n";
        let error = apply_context_defaults(personal, CANONICAL, None).unwrap_err();
        assert_eq!(error, "personal Codex config is invalid");
        assert!(!error.contains("do not echo"));

        let missing_default =
            apply_context_defaults(personal, "model_context_window = 1\n", None).unwrap_err();
        assert_eq!(
            missing_default,
            "canonical Codex context defaults are missing or invalid"
        );
    }
}
