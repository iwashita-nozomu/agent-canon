// @dependency-start
// contract implementation
// responsibility Reconstructs and validates the canonical v2 public skill/dependency graph and its Mermaid reader artifact.
// upstream design ../../../../../../documents/design/skill-tool-invocation-graph.md owns graph identity and readback rules
// upstream implementation ./skill_routes.rs supplies catalog, route, dependency, and invocation-order values
// upstream implementation ../runtime_boundary.rs owns external artifact writes
// downstream implementation ../main.rs exposes the native graph writer
// @dependency-end

use super::skill_routes::{
    derive_skill_invocation_order, load_skill_catalog, load_skill_dependency_map,
    load_skill_route_rules, SkillRoutingRule,
};
use crate::python_cli_integer::is_argparse_negative_number;
use crate::python_cli_options::{resolve_long_option_prefix, LongOptionError};
use crate::runtime_boundary::RuntimeArtifactBoundary;
use icu_casemap::CaseMapper;
use icu_normalizer::ComposingNormalizer;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use yaml_rust2::Yaml;

pub const GRAPH_SCHEMA: &str = "agent_canon.skill_tool_invocation_graph.v2";
pub const GRAPH_ARTIFACT_ID: &str = "skill-tool-invocation-graph";
const DEFAULT_EXTERNAL_GRAPH_PATH: &str = "graphs/skill-dependency-graph.md";

#[derive(Clone, Copy)]
enum GraphCliOption {
    Help,
    Root,
    Output,
    RuntimeRoot,
}

const GRAPH_CLI_OPTIONS: &[(&str, GraphCliOption)] = &[
    ("--help", GraphCliOption::Help),
    ("--root", GraphCliOption::Root),
    ("--output", GraphCliOption::Output),
    ("--runtime-root", GraphCliOption::RuntimeRoot),
];

struct GraphCliArgs {
    root: PathBuf,
    output: Option<PathBuf>,
    runtime_root: Option<PathBuf>,
}

const GRAPH_USAGE: &str = "usage: agent-canon skill-dependency-map graph [--root ROOT] [--output OUTPUT] [--runtime-root RUNTIME_ROOT]";
fn default_source_root() -> PathBuf {
    env::var_os("AGENT_CANON_SOURCE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(4)
                .expect("native crate is nested below source root")
                .to_path_buf()
        })
}

fn parse_graph_cli(args: &[String]) -> Result<Option<GraphCliArgs>, String> {
    let Some(command) = args.first() else {
        return Err("the following arguments are required: command".to_owned());
    };
    if matches!(command.as_str(), "-h" | "--help") {
        return Ok(None);
    }
    if command != "graph" {
        return Err(format!("unexpected command: {command}"));
    }
    let mut parsed = GraphCliArgs {
        root: default_source_root(),
        output: None,
        runtime_root: None,
    };
    let mut index = 1;
    while index < args.len() {
        let token = &args[index];
        if matches!(token.as_str(), "-h" | "--help") {
            return Ok(None);
        }
        if !token.starts_with("--") {
            return Err(format!("unrecognized arguments: {token}"));
        }
        let (option_text, inline_value) = match token.split_once('=') {
            Some((option, value)) => (option, Some(value.to_owned())),
            None => (token.as_str(), None),
        };
        let option = resolve_long_option_prefix(option_text, GRAPH_CLI_OPTIONS).map_err(
            |error| match error {
                LongOptionError::Unrecognized => format!("unrecognized arguments: {token}"),
                LongOptionError::Ambiguous(_) => format!("ambiguous option: {option_text}"),
            },
        )?;
        if matches!(option, GraphCliOption::Help) {
            if inline_value.is_some() {
                return Err(format!("ignored explicit argument for --help: {token}"));
            }
            return Ok(None);
        }
        let value = if let Some(value) = inline_value {
            value
        } else {
            index += 1;
            let Some(value) = args.get(index) else {
                return Err(format!("argument {option_text}: expected one argument"));
            };
            if value.starts_with('-') && !is_argparse_negative_number(value) {
                return Err(format!("argument {option_text}: expected one argument"));
            }
            value.clone()
        };
        match option {
            GraphCliOption::Root => parsed.root = PathBuf::from(value),
            GraphCliOption::Output => parsed.output = Some(PathBuf::from(value)),
            GraphCliOption::RuntimeRoot => parsed.runtime_root = Some(PathBuf::from(value)),
            GraphCliOption::Help => unreachable!(),
        }
        index += 1;
    }
    Ok(Some(parsed))
}

/// Run the former skill dependency map operations through the native graph owner.
pub fn run_graph_cli(args: &[String]) -> i32 {
    let parsed = match parse_graph_cli(args) {
        Ok(Some(parsed)) => parsed,
        Ok(None) => {
            println!("{}", GRAPH_USAGE);
            return 0;
        }
        Err(error) => {
            eprintln!("{}\n{error}", GRAPH_USAGE);
            return 2;
        }
    };
    let root = resolve_root(&parsed.root);
    match write_graph_artifacts(&root, &parsed) {
        Ok((graph, markdown, json_path)) => {
            println!(
                "SKILL_TOOL_INVOCATION_GRAPH=pass schema={} skills={} commands={} tools={} edges={} json={} mermaid={}",
                GRAPH_SCHEMA,
                graph.get("skill_count").and_then(Value::as_u64).unwrap_or(0),
                array_len(&graph, "commands").unwrap_or(0),
                array_len(&graph, "tools").unwrap_or(0),
                array_len(&graph, "edges").unwrap_or(0),
                json_path.display(),
                markdown.display()
            );
            0
        }
        Err(error) => {
            eprintln!("SKILL_TOOL_INVOCATION_GRAPH=fail reason={error}");
            2
        }
    }
}

fn graph_output_path(root: &Path, output: &Path) -> Result<PathBuf, String> {
    let expanded = crate::path_expansion::expand_user_path(output)
        .map_err(|error| format!("output_path_invalid:{error}"))?;
    let candidate = if expanded.is_absolute() {
        expanded
    } else {
        root.join(expanded)
    };
    let mut normalized = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                if normalized.file_name().is_some() {
                    normalized.pop();
                }
            }
            Component::Normal(name) => normalized.push(name),
        }
    }
    if !normalized.is_absolute() {
        return Err(format!("output_path_invalid:{}", normalized.display()));
    }
    Ok(normalized)
}

fn graph_runtime_boundary(
    root: &Path,
    runtime_root: Option<&Path>,
    required_code: &str,
    invalid_code: &str,
) -> Result<RuntimeArtifactBoundary, String> {
    RuntimeArtifactBoundary::for_source(root, runtime_root, true).map_err(|error| {
        if error.contains("explicit runtime root required") {
            format!("{required_code}:pass --runtime-root or set AGENT_CANON_RUNTIME_ROOT")
        } else {
            format!("{invalid_code}:{error}")
        }
    })
}

fn write_graph_artifacts(
    root: &Path,
    options: &GraphCliArgs,
) -> Result<(Value, PathBuf, PathBuf), String> {
    let root = resolve_root(root);
    let output = options
        .output
        .as_deref()
        .map(|path| graph_output_path(&root, path))
        .transpose()?;
    let runtime_root = options
        .runtime_root
        .as_deref()
        .or_else(|| output.as_deref().and_then(Path::parent));
    let boundary = graph_runtime_boundary(
        &root,
        runtime_root,
        "runtime_root_required",
        "runtime_output_invalid",
    )?;
    let markdown = boundary
        .resolve(
            output
                .as_deref()
                .unwrap_or_else(|| Path::new(DEFAULT_EXTERNAL_GRAPH_PATH)),
        )
        .map_err(|error| format!("runtime_output_invalid:{error}"))?;
    require_markdown(&markdown)?;
    let json = markdown.with_extension("json");
    let graph = build_graph(&root)?;
    for (path, bytes) in [
        (&markdown, render_graph_mermaid(&graph)?),
        (&json, canonical_json(&graph)?),
    ] {
        boundary
            .atomic_write_text(path, &bytes, 0o644)
            .map_err(|error| format!("output_write_failed:{}:{error}", path.display()))?;
    }
    Ok((graph, markdown, json))
}

fn require_markdown(path: &Path) -> Result<(), String> {
    if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
        return Err(format!("expected_markdown_path:{}", path.display()));
    }
    Ok(())
}

const GRAPH_HEADER: &str =
    "<!-- Generated from the public skill/dependency graph; do not edit by hand. -->";
const SOURCE_KINDS: &[&str] = &[
    "identity", "edge", "field", "phase", "branch", "module", "evidence", "time",
];
const IDENTITY_KINDS: &[&str] = &[
    "skill",
    "phase",
    "command",
    "tool",
    "capability",
    "edge",
    "source",
    "manifest",
    "readback",
];
const EDGE_TYPES: &[&str] = &[
    "prerequisite",
    "successor",
    "order",
    "routing",
    "parallel",
    "invocation",
    "tool-resolution",
];
const IDENTIFIER_FIELDS: &[&str] = &[
    "adapter_id",
    "alias",
    "alias_of",
    "argument_schema_id",
    "capability_id",
    "edge_id",
    "id",
    "kind",
    "owner_id",
    "phase_id",
    "schema",
    "skill_id",
    "source_id",
    "target_id",
    "tool_id",
];

#[derive(Default)]
struct IdentityStore {
    records: Vec<Value>,
    by_key: BTreeMap<(String, String), Value>,
    by_digest: BTreeMap<String, Vec<u8>>,
    by_payload: BTreeMap<Vec<u8>, (String, String)>,
}

impl IdentityStore {
    fn add(&mut self, kind: &str, identity_id: &str, payload: &Value) -> Result<Value, String> {
        if !IDENTITY_KINDS.contains(&kind) {
            return Err(format!("invalid_identity_kind:{kind}"));
        }
        let canonical_kind = normalize_identifier(kind);
        let canonical_id = normalize_identifier(identity_id);
        let normalized = canonicalize(payload, None)?;
        let preimage = identity_preimage(&canonical_id, &canonical_kind, &normalized)?;
        let digest = sha256_hex(&preimage);
        let key = (canonical_kind.clone(), canonical_id.clone());
        if let Some(existing) = self.by_key.get(&key) {
            if string_field(existing, "digest")? != digest.as_str()
                || get(existing, "canonical_payload") != Some(&normalized)
            {
                return Err(format!("identity_collision:{kind}:{identity_id}"));
            }
            return reference(existing);
        }
        if self
            .by_digest
            .get(&digest)
            .is_some_and(|old_preimage| old_preimage != &preimage)
        {
            return Err(format!("digest_collision:{digest}"));
        }
        let payload_key = canonical_bytes(&normalized)?;
        if let Some((old_kind, old_id)) = self.by_payload.get(&payload_key) {
            return Err(format!(
                "identity_collision:payload_duplicate:{old_kind}:{old_id}:{canonical_kind}:{canonical_id}"
            ));
        }
        let record = json!({
            "id": canonical_id,
            "digest": digest,
            "kind": canonical_kind,
            "canonical_payload": normalized,
        });
        self.records.push(record.clone());
        self.by_key.insert(key.clone(), record);
        self.by_digest.insert(digest.clone(), preimage);
        self.by_payload
            .insert(payload_key, (canonical_kind, canonical_id));
        Ok(json!({"id": key.1, "digest": digest}))
    }

    fn require(&self, reference: &Value) -> Result<Value, String> {
        let identity_id = reference
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "digest_mismatch:malformed_ref".to_owned())?;
        let digest = reference
            .get("digest")
            .and_then(Value::as_str)
            .ok_or_else(|| "digest_mismatch:malformed_ref".to_owned())?;
        let canonical_id = normalize_identifier(identity_id);
        let matches = self
            .records
            .iter()
            .filter(|record| {
                record.get("id").and_then(Value::as_str) == Some(canonical_id.as_str())
            })
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return Err(format!("digest_mismatch:missing_ref:{identity_id}"));
        }
        let record = matches[0];
        if record.get("digest").and_then(Value::as_str) != Some(digest) {
            return Err(format!("digest_mismatch:ref:{identity_id}"));
        }
        let kind = string_field(record, "kind")?;
        let payload = get(record, "canonical_payload")
            .ok_or_else(|| format!("digest_mismatch:record:{identity_id}"))?;
        if identity_digest(&canonical_id, kind, payload)? != digest {
            return Err(format!("digest_mismatch:record:{identity_id}"));
        }
        Ok(record.clone())
    }
}

pub fn build_graph(root: &Path) -> Result<Value, String> {
    let root = resolve_root(root);
    let catalog = load_skill_catalog(&root)?;
    let skill_ids = skill_ids_from_catalog(&catalog)?;
    if skill_ids.is_empty() {
        return Err("skill_tool_invocation_graph_skill_count:0".to_owned());
    }
    let rules = load_skill_dependency_map(&root, Some(&skill_ids))?;
    let route_rules = load_skill_route_rules(&root)?;
    let route_by_skill = route_rules
        .iter()
        .map(|rule| (rule.skill.clone(), rule))
        .collect::<BTreeMap<_, _>>();
    let rule_by_skill = skill_ids
        .iter()
        .map(|skill| {
            rules
                .get(skill)
                .map(|rule| (skill.clone(), rule))
                .ok_or_else(|| "skill_tool_invocation_graph_skill_identity_mismatch".to_owned())
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    if skill_ids
        .iter()
        .any(|skill| !route_by_skill.contains_key(skill))
        || route_by_skill.len() != skill_ids.len()
        || rule_by_skill.len() != skill_ids.len()
    {
        return Err("skill_tool_invocation_graph_skill_identity_mismatch".to_owned());
    }
    let invocation_order = derive_skill_invocation_order(&skill_ids, &route_rules)?;
    let invocation_ordinals = invocation_order
        .iter()
        .enumerate()
        .map(|(index, skill)| (skill.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut identities = IdentityStore::default();
    let mut source_inventory = Vec::new();
    let mut skill_refs = BTreeMap::new();
    let mut capability_refs = Vec::new();

    for (skill_ordinal, skill) in skill_ids.iter().enumerate() {
        let rule = rule_by_skill[skill];
        let route = route_by_skill[skill];
        let capability_ids = route
            .capabilities
            .iter()
            .map(|capability| format!("capability:{skill}:{}", capability.capability_id))
            .collect::<Vec<_>>();
        let skill_ref = identities.add(
            "skill",
            &format!("skill:{skill}"),
            &json!({
                "id": skill,
                "catalog_locator": format!("agents/skills/catalog.yaml#skill:{skill}"),
                "canonical_doc": format!("agents/skills/{skill}.md"),
                "shim": format!(".codex/personal/skills/{skill}/SKILL.md"),
                "command_ids": [],
                "capability_ids": capability_ids,
                "phase_ids": [],
            }),
        )?;
        skill_refs.insert(skill.clone(), skill_ref.clone());
        source_record(
            &mut identities,
            &mut source_inventory,
            "identity",
            &format!("agents/skills/catalog.yaml#skill:{skill}"),
            skill_ordinal,
            Some(&skill_ref),
            json!({"responsibility_group": rule.responsibility_group}),
        )?;
        source_record(
            &mut identities,
            &mut source_inventory,
            "time",
            &format!("agents/skills/skill-dependencies.yaml#invocation:{skill}"),
            invocation_ordinals[skill],
            Some(&skill_ref),
            json!({"invocation_ordinal": invocation_ordinals[skill]}),
        )?;
        for capability in &route.capabilities {
            let capability_id = format!("capability:{skill}:{}", capability.capability_id);
            let capability_ref = identities.add(
                "capability",
                &capability_id,
                &json!({
                    "id": capability.capability_id,
                    "owner_id": skill,
                    "type": capability.activation,
                    "phase_id": format!("phase:{skill}:conditional"),
                }),
            )?;
            source_record(
                &mut identities,
                &mut source_inventory,
                "branch",
                &format!(
                    "agents/skills/catalog.yaml#capability:{}",
                    capability.capability_id
                ),
                capability_refs.len(),
                Some(&capability_ref),
                json!({"owner": capability.owner, "phase": capability.phase}),
            )?;
            capability_refs.push((capability_id, capability_ref));
        }
    }

    let source_snapshot = source_snapshot(&root, &route_rules)?;
    for (key, locator) in [
        ("catalog_sha256", "agents/skills/catalog.yaml"),
        (
            "dependencies_sha256",
            "agents/skills/skill-dependencies.yaml",
        ),
        ("reader_index_sha256", "agents/canonical/skills.md"),
        ("route_packet_sha256", "agents/skills/catalog.yaml#routing"),
    ] {
        let evidence_ordinal = source_inventory.len();
        source_record(
            &mut identities,
            &mut source_inventory,
            "evidence",
            locator,
            evidence_ordinal,
            None,
            json!({"source_name": key, "sha256": source_snapshot[key]}),
        )?;
    }

    let mut edges = Vec::new();
    let mut edge_order = 0usize;
    for skill in &skill_ids {
        let rule = rule_by_skill[skill];
        for prerequisite in &rule.required_prerequisites {
            add_edge(
                (&mut identities, &mut edges, &mut source_inventory),
                "prerequisite",
                &skill_refs[prerequisite],
                &skill_refs[skill],
                edge_order,
                json!({}),
            )?;
            edge_order += 1;
        }
        for successor in &rule.successors {
            add_edge(
                (&mut identities, &mut edges, &mut source_inventory),
                "successor",
                &skill_refs[skill],
                &skill_refs[successor],
                edge_order,
                json!({}),
            )?;
            edge_order += 1;
        }
        for constraint in &rule.order_constraints {
            add_edge(
                (&mut identities, &mut edges, &mut source_inventory),
                "order",
                &skill_refs[&constraint.before],
                &skill_refs[&constraint.after],
                edge_order,
                json!({"reason": constraint.reason}),
            )?;
            edge_order += 1;
        }
        for candidate in &rule.routing_candidates {
            add_edge(
                (&mut identities, &mut edges, &mut source_inventory),
                "routing",
                &skill_refs[skill],
                &skill_refs[candidate],
                edge_order,
                json!({}),
            )?;
            edge_order += 1;
        }
        for other in &rule.parallel_independent {
            if skill < other {
                add_edge(
                    (&mut identities, &mut edges, &mut source_inventory),
                    "parallel",
                    &skill_refs[skill],
                    &skill_refs[other],
                    edge_order,
                    json!({}),
                )?;
                edge_order += 1;
            }
        }
    }
    if !skill_ids.iter().any(|skill| skill == "dependency-design") {
        return Err("skill_tool_invocation_graph_dependency-design_omission".to_owned());
    }
    if edges.iter().any(|edge| {
        edge.get("display_label")
            .and_then(Value::as_str)
            .is_none_or(|kind| !EDGE_TYPES.contains(&kind))
    }) {
        return Err("skill_tool_invocation_graph_unknown_edge_type".to_owned());
    }

    let skills = skill_ids
        .iter()
        .map(|skill| {
            projection_entry(
                &skill_refs[skill],
                skill,
                Some(invocation_ordinals[skill]),
                Some("skill"),
            )
        })
        .collect::<Vec<_>>();
    let capabilities = capability_refs
        .iter()
        .map(|(label, reference)| projection_entry(reference, label, None, None))
        .collect::<Vec<_>>();
    let invocation = invocation_order
        .iter()
        .map(|skill| json!({"ref": skill_refs[skill], "order": invocation_ordinals[skill]}))
        .collect::<Vec<_>>();
    let responsibility_groups = rule_by_skill
        .iter()
        .map(|(skill, rule)| (skill.clone(), json!(rule.responsibility_group)))
        .collect::<Map<_, _>>();
    let graph_source_counts = source_counts(&source_inventory);
    let mut graph = json!({
        "schema": GRAPH_SCHEMA,
        "version": 2,
        "artifact_id": GRAPH_ARTIFACT_ID,
        "skill_count": skill_ids.len(),
        "skills": skills,
        "phases": [],
        "commands": [],
        "tools": [],
        "capabilities": capabilities,
        "edges": edges,
        "invocation_order": invocation,
        "source_snapshot": source_snapshot,
        "source_inventory": source_inventory,
        "source_counts": graph_source_counts,
        "responsibility_groups": responsibility_groups,
        "projection_digests": {},
    });
    let projection_digests = projection_digests(&graph)?;
    graph["projection_digests"] = projection_digests;
    let identity_refs = identities
        .records
        .iter()
        .map(reference)
        .collect::<Result<Vec<_>, _>>()?;
    let edge_refs = graph["edges"]
        .as_array()
        .ok_or_else(|| "graph_edges_not_array".to_owned())?
        .iter()
        .map(|edge| {
            get(edge, "edge_ref")
                .cloned()
                .ok_or_else(|| "edge_ref_missing".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let source_digest = digest_value(&graph["source_snapshot"])?;
    let manifest_payload = json!({
        "id": "manifest:skill-tool-invocation-graph",
        "source_digest": source_digest,
        "identity_refs": identity_refs,
        "edge_refs": edge_refs,
        "counts": {
            "skills": skills_len(&graph)?,
            "phases": array_len(&graph, "phases")?,
            "commands": array_len(&graph, "commands")?,
            "tools": array_len(&graph, "tools")?,
            "edges": array_len(&graph, "edges")?,
        },
    });
    let manifest_ref = identities.add(
        "manifest",
        "manifest:skill-tool-invocation-graph",
        &manifest_payload,
    )?;
    let readback_payload = json!({
        "id": "readback:skill-tool-invocation-graph",
        "source_digest": source_digest,
        "projection_digests": graph["projection_digests"],
        "manifest_ref": manifest_ref,
        "counts": graph["source_counts"],
    });
    let readback_ref = identities.add(
        "readback",
        "readback:skill-tool-invocation-graph",
        &readback_payload,
    )?;
    graph["identity_records"] = Value::Array(identities.records.clone());
    graph["manifest"] = json!({
        "ref": manifest_ref,
        "source_digest": source_digest,
        "identity_refs": identity_refs,
        "edge_refs": edge_refs,
        "counts": manifest_payload["counts"],
    });
    graph["manifest_digest"] = manifest_ref["digest"].clone();
    graph["source_digests"] = json!({
        "catalog_sha256": source_snapshot["catalog_sha256"],
        "dependencies_sha256": source_snapshot["dependencies_sha256"],
        "reader_index_sha256": source_snapshot["reader_index_sha256"],
        "route_packet_sha256": source_snapshot["route_packet_sha256"],
    });
    graph["readback_ref"] = readback_ref.clone();
    graph["graph_digest"] = Value::String(digest_value(&without_fields(
        &graph,
        &["graph_digest", "json_digest", "mermaid_digest", "readback"],
    )?)?);
    let mermaid = render_graph_mermaid(&graph)?;
    graph["mermaid_digest"] = json!(sha256_hex(mermaid.as_bytes()));
    graph["readback"] = json!({
        "ref": readback_ref,
        "source_digest": source_digest,
        "graph_digest": graph["graph_digest"],
        "mermaid_digest": graph["mermaid_digest"],
        "json_digest": "",
        "projection_digests": graph["projection_digests"],
        "counts": graph["source_counts"],
    });
    graph["json_digest"] = Value::String(digest_value(&without_fields(
        &graph,
        &["json_digest", "readback", "mermaid_digest"],
    )?)?);
    graph["readback"]["json_digest"] = graph["json_digest"].clone();
    validate_projection_refs(&graph, &identities)?;
    Ok(graph)
}

fn yaml_field<'a>(value: &'a Yaml, key: &str) -> Option<&'a Yaml> {
    value
        .as_hash()?
        .iter()
        .find_map(|(candidate, value)| (candidate.as_str() == Some(key)).then_some(value))
}

fn skill_ids_from_catalog(catalog: &Yaml) -> Result<Vec<String>, String> {
    let families = yaml_field(catalog, "skill_families")
        .and_then(Yaml::as_vec)
        .ok_or_else(|| "skill_families must be a list".to_owned())?;
    let mut ids = Vec::with_capacity(families.len());
    for (index, family) in families.iter().enumerate() {
        let field = format!("skill_families[{index}]");
        let id = yaml_field(family, "id")
            .and_then(Yaml::as_str)
            .ok_or_else(|| format!("{field}.id is required"))?;
        ids.push(id.to_owned());
    }
    Ok(ids)
}

fn source_snapshot(root: &Path, rules: &[SkillRoutingRule]) -> Result<Value, String> {
    let route_packet = rules.iter().map(route_snapshot_entry).collect::<Vec<_>>();
    let catalog_sha256 = file_digest(root, "agents/skills/catalog.yaml")?;
    let dependencies_sha256 = file_digest(root, "agents/skills/skill-dependencies.yaml")?;
    let reader_index_sha256 = file_digest(root, "agents/canonical/skills.md")?;
    let route_packet_sha256 = digest_value(&Value::Array(route_packet))?;
    Ok(json!({
        "catalog_sha256": catalog_sha256,
        "dependencies_sha256": dependencies_sha256,
        "reader_index_sha256": reader_index_sha256,
        "route_packet_sha256": route_packet_sha256,
        "source_locators": {
            "catalog_sha256": "agents/skills/catalog.yaml",
            "dependencies_sha256": "agents/skills/skill-dependencies.yaml",
            "reader_index_sha256": "agents/canonical/skills.md",
            "route_packet_sha256": "agents/skills/catalog.yaml#routing",
        },
    }))
}

fn route_snapshot_entry(rule: &SkillRoutingRule) -> Value {
    let capabilities = rule
        .capabilities
        .iter()
        .map(|capability| {
            json!({
                "id": capability.capability_id,
                "owner": capability.owner,
                "phase": capability.phase,
                "activation": capability.activation,
                "exclusive": capability.exclusive,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "skill": rule.skill,
        "stage_policy": rule.stage_policy,
        "responsibility_group": rule.responsibility_group,
        "related_skills": rule.related_skills,
        "capabilities": capabilities,
        "required_prerequisites": rule.required_prerequisites,
        "successors": rule.successors,
    })
}

fn file_digest(root: &Path, relative: &str) -> Result<String, String> {
    let path = root.join(relative);
    if !path.is_file() {
        return Err(format!(
            "skill_tool_invocation_graph_missing_source:{relative}"
        ));
    }
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
}

fn source_record(
    identities: &mut IdentityStore,
    inventory: &mut Vec<Value>,
    source_kind: &str,
    locator: &str,
    ordinal: usize,
    subject: Option<&Value>,
    extra: Value,
) -> Result<Value, String> {
    if !SOURCE_KINDS.contains(&source_kind) {
        return Err(format!("invalid_source_kind:{source_kind}"));
    }
    let mut payload = json!({
        "source_kind": source_kind,
        "source_locator": locator,
        "ordinal": ordinal,
        "subject_ref": subject.cloned().unwrap_or(Value::Null),
    });
    if let (Some(target), Some(extra)) = (payload.as_object_mut(), extra.as_object()) {
        for (key, value) in extra {
            target.insert(key.clone(), value.clone());
        }
    }
    let source_id = format!(
        "source:{source_kind}:{ordinal:05}:{}",
        &digest_value(&payload)?[..16]
    );
    let source_ref = identities.add("source", &source_id, &payload)?;
    inventory.push(json!({
        "ref": source_ref,
        "kind": source_kind,
        "source_locator": locator,
        "ordinal": ordinal,
    }));
    Ok(source_ref)
}

fn add_edge(
    output: (&mut IdentityStore, &mut Vec<Value>, &mut Vec<Value>),
    edge_type: &str,
    source: &Value,
    target: &Value,
    order: usize,
    attributes: Value,
) -> Result<(), String> {
    let (identities, edges, inventory) = output;
    if !EDGE_TYPES.contains(&edge_type) {
        return Err(format!("unknown_edge_type:{edge_type}"));
    }
    let edge_id = format!("edge:{:05}", edges.len());
    let payload = json!({
        "id": edge_id,
        "kind": edge_type,
        "source_id": string_field(source, "id")?,
        "target_id": string_field(target, "id")?,
        "order": order,
        "attributes": attributes,
    });
    let edge_ref = identities.add("edge", &edge_id, &payload)?;
    edges.push(json!({
        "edge_ref": edge_ref,
        "source_ref": source,
        "target_ref": target,
        "display_label": edge_type,
    }));
    source_record(
        identities,
        inventory,
        "edge",
        &format!("graph:edge:{:05}", edges.len() - 1),
        edges.len() - 1,
        Some(&edge_ref),
        json!({
            "edge_type": edge_type,
            "source_ref": source,
            "target_ref": target,
            "order": order,
        }),
    )?;
    Ok(())
}

fn projection_entry(
    reference: &Value,
    label: &str,
    order: Option<usize>,
    kind: Option<&str>,
) -> Value {
    let mut result = json!({"ref": reference, "display_label": label});
    if let Some(order) = order {
        result["order"] = json!(order);
    }
    if let Some(kind) = kind {
        result["kind"] = json!(kind);
    }
    result
}

fn source_counts(inventory: &[Value]) -> Value {
    let mut counts = SOURCE_KINDS
        .iter()
        .map(|kind| ((*kind).to_owned(), json!(0)))
        .collect::<Map<_, _>>();
    for item in inventory {
        if let Some(kind) = item.get("kind").and_then(Value::as_str) {
            if let Some(count) = counts.get_mut(kind) {
                *count = json!(count.as_u64().unwrap_or_default() + 1);
            }
        }
    }
    Value::Object(counts)
}

fn projection_digests(graph: &Value) -> Result<Value, String> {
    let mut nodes = Map::new();
    for field in ["skills", "phases", "commands", "tools", "capabilities"] {
        nodes.insert(
            field.to_owned(),
            get(graph, field)
                .cloned()
                .ok_or_else(|| format!("graph_projection_missing:{field}"))?,
        );
    }
    Ok(json!({
        "nodes": digest_value(&Value::Object(nodes))?,
        "edges": digest_value(get(graph, "edges").ok_or_else(|| "graph_edges_missing".to_owned())?)?,
        "invocation_order": digest_value(get(graph, "invocation_order").ok_or_else(|| "graph_invocation_order_missing".to_owned())?)?,
    }))
}

fn validate_projection_refs(graph: &Value, identities: &IdentityStore) -> Result<(), String> {
    for field in ["skills", "phases", "commands", "tools", "capabilities"] {
        for item in array(graph, field)? {
            let reference =
                get(item, "ref").ok_or_else(|| format!("projection_ref_missing:{field}"))?;
            identities.require(reference)?;
            if item.get("canonical_payload").is_some()
                || item.get("logical_argv").is_some()
                || item.get("execution_argv").is_some()
            {
                return Err(format!("payload_leak:{field}"));
            }
        }
    }
    for edge in array(graph, "edges")? {
        for field in ["edge_ref", "source_ref", "target_ref"] {
            let reference =
                get(edge, field).ok_or_else(|| format!("projection_ref_missing:edges.{field}"))?;
            identities.require(reference)?;
        }
    }
    Ok(())
}

fn canonicalize(value: &Value, field: Option<&str>) -> Result<Value, String> {
    match value {
        Value::String(text) => {
            if field.is_some_and(|field| IDENTIFIER_FIELDS.contains(&field)) {
                Ok(Value::String(normalize_identifier(text)))
            } else {
                Ok(Value::String(normalize_nfc(text)))
            }
        }
        Value::Array(items) => items
            .iter()
            .map(|item| canonicalize(item, field))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        Value::Object(object) => {
            let mut normalized = Map::new();
            for (key, item) in object {
                let normalized_key = normalize_nfc(key);
                normalized.insert(
                    normalized_key.clone(),
                    canonicalize(item, Some(&normalized_key))?,
                );
            }
            Ok(Value::Object(normalized))
        }
        _ => Ok(value.clone()),
    }
}

fn canonical_bytes(value: &Value) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&canonicalize(value, None)?).map_err(|error| error.to_string())
}

fn canonical_json(value: &Value) -> Result<String, String> {
    String::from_utf8(canonical_bytes(value)?).map_err(|error| error.to_string())
}

fn digest_value(value: &Value) -> Result<String, String> {
    Ok(sha256_hex(&canonical_bytes(value)?))
}

fn identity_preimage(identity_id: &str, kind: &str, payload: &Value) -> Result<Vec<u8>, String> {
    let canonical_payload = canonical_bytes(payload)?;
    let canonical_id = normalize_identifier(identity_id);
    let canonical_kind = normalize_identifier(kind);
    let mut preimage = Vec::with_capacity(
        b"agent-canon".len()
            + GRAPH_SCHEMA.len()
            + identity_id.len()
            + kind.len()
            + canonical_payload.len()
            + 4,
    );
    let parts: [&[u8]; 5] = [
        b"agent-canon",
        b"skill-tool-invocation-graph.v2",
        canonical_id.as_bytes(),
        canonical_kind.as_bytes(),
        canonical_payload.as_slice(),
    ];
    for part in parts {
        if !preimage.is_empty() {
            preimage.push(0);
        }
        preimage.extend_from_slice(part);
    }
    Ok(preimage)
}

fn identity_digest(identity_id: &str, kind: &str, payload: &Value) -> Result<String, String> {
    Ok(sha256_hex(&identity_preimage(identity_id, kind, payload)?))
}

fn normalize_identifier(value: &str) -> String {
    let normalized = ComposingNormalizer::new_nfkc().normalize(value);
    CaseMapper::new().fold_string(&normalized)
}

fn normalize_nfc(value: &str) -> String {
    ComposingNormalizer::new_nfc().normalize(value)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02x}");
    }
    text
}

fn reference(record: &Value) -> Result<Value, String> {
    Ok(json!({
        "id": string_field(record, "id")?,
        "digest": string_field(record, "digest")?,
    }))
}

fn get<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object()?.get(key)
}

fn string_field<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    get(value, key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("graph_string_missing:{key}"))
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value], String> {
    get(value, key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("graph_array_missing:{key}"))
}

fn array_len(value: &Value, key: &str) -> Result<usize, String> {
    Ok(array(value, key)?.len())
}

fn skills_len(value: &Value) -> Result<usize, String> {
    array_len(value, "skills")
}

fn without_fields(value: &Value, excluded: &[&str]) -> Result<Value, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "graph_object_expected".to_owned())?;
    let mut projected = object.clone();
    for field in excluded {
        projected.remove(*field);
    }
    Ok(Value::Object(projected))
}

fn resolve_root(root: &Path) -> PathBuf {
    root.canonicalize().unwrap_or_else(|_| {
        if root.is_absolute() {
            root.to_path_buf()
        } else {
            std::env::current_dir()
                .map(|cwd| cwd.join(root))
                .unwrap_or_else(|_| root.to_path_buf())
        }
    })
}

fn safe_mermaid_id(value: &str) -> String {
    let mut result = String::from("n_");
    for character in value.chars() {
        result.push(if character.is_alphanumeric() {
            character
        } else {
            '_'
        });
    }
    result
}

fn mermaid_label(value: &str) -> String {
    value
        .replace('"', "'")
        .replace('\n', " ")
        .replace('[', "(")
        .replace(']', ")")
}

fn rendered_node_label(item: &Value) -> Result<String, String> {
    let reference = get(item, "ref").ok_or_else(|| "projection_ref_missing".to_owned())?;
    let display = mermaid_label(string_field(item, "display_label")?);
    let digest = string_field(reference, "digest")?;
    if let Some(order) = get(item, "order") {
        Ok(format!(
            "{display} (order={}; ref={digest})",
            order
                .as_u64()
                .ok_or_else(|| "projection_order_invalid".to_owned())?
        ))
    } else {
        Ok(format!("{display} (ref={digest})"))
    }
}

fn rendered_edge_label(edge: &Value, payload: &Value) -> Result<String, String> {
    let edge_ref = get(edge, "edge_ref").ok_or_else(|| "edge_ref_missing".to_owned())?;
    Ok(format!(
        "{} (order={}; ref={})",
        string_field(edge, "display_label")?,
        get(payload, "order")
            .and_then(Value::as_u64)
            .ok_or_else(|| "edge_order_invalid".to_owned())?,
        string_field(edge_ref, "digest")?
    ))
}

/// Render the exact generated Mermaid reader artifact for a canonical graph.
pub fn render_graph_mermaid(graph: &Value) -> Result<String, String> {
    let mut lines = vec![
        GRAPH_HEADER.to_owned(),
        "# Public Skill Dependency Graph".to_owned(),
        String::new(),
        format!(
            "<!-- graph_digest={} -->",
            string_field(graph, "graph_digest")?
        ),
        "```mermaid".to_owned(),
        "graph LR".to_owned(),
    ];
    let skills = array(graph, "skills")?;
    let groups_by_skill = get(graph, "responsibility_groups")
        .and_then(Value::as_object)
        .ok_or_else(|| "responsibility_groups_invalid".to_owned())?;
    let mut groups = BTreeMap::<String, Vec<Value>>::new();
    for item in skills {
        let reference = get(item, "ref").ok_or_else(|| "projection_ref_missing".to_owned())?;
        let identity_id = string_field(reference, "id")?;
        let skill = identity_id
            .strip_prefix("skill:")
            .ok_or_else(|| format!("skill_identity_invalid:{identity_id}"))?;
        let group = groups_by_skill
            .get(skill)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("responsibility_group_missing:{skill}"))?;
        groups
            .entry(group.to_owned())
            .or_default()
            .push(item.clone());
    }
    for (group, members) in &groups {
        lines.push(format!(
            "  subgraph responsibility_{}[\"Responsibility: {}\"]",
            safe_mermaid_id(group),
            mermaid_label(group)
        ));
        for item in members {
            let reference = get(item, "ref").ok_or_else(|| "projection_ref_missing".to_owned())?;
            let identity_id = string_field(reference, "id")?;
            let digest = string_field(reference, "digest")?;
            let order = get(item, "order")
                .and_then(Value::as_u64)
                .ok_or_else(|| "skill_projection_order_invalid".to_owned())?;
            lines.push(format!(
                "    %% node kind=skill id={identity_id} digest={digest} order={order}"
            ));
            lines.push(format!(
                "    {}[\"{}\"]",
                safe_mermaid_id(identity_id),
                rendered_node_label(item)?
            ));
        }
        lines.push("  end".to_owned());
    }
    let identities = array(graph, "identity_records")?
        .iter()
        .map(|record| Ok((string_field(record, "id")?.to_owned(), record.clone())))
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    for (kind, field, title) in [
        ("tool", "tools", "ToolID catalog"),
        ("capability", "capabilities", "Typed capabilities"),
    ] {
        let entries = array(graph, field)?;
        if entries.is_empty() {
            continue;
        }
        lines.push(format!("  subgraph {kind}_catalog[\"{title}\"]"));
        for item in entries {
            let reference = get(item, "ref").ok_or_else(|| "projection_ref_missing".to_owned())?;
            let identity_id = string_field(reference, "id")?;
            let digest = string_field(reference, "digest")?;
            let order = get(item, "order")
                .and_then(Value::as_u64)
                .unwrap_or_default();
            lines.push(format!(
                "    %% node kind={kind} id={identity_id} digest={digest} order={order}"
            ));
            lines.push(format!(
                "    {}[[\"{}\"]]",
                safe_mermaid_id(identity_id),
                rendered_node_label(item)?
            ));
        }
        lines.push("  end".to_owned());
    }
    for source in array(graph, "source_inventory")? {
        let reference = get(source, "ref").ok_or_else(|| "source_ref_missing".to_owned())?;
        let locator = string_field(source, "source_locator")?.replace(' ', "%20");
        lines.push(format!(
            "  %% source kind={} id={} digest={} locator={} ordinal={}",
            string_field(source, "kind")?,
            string_field(reference, "id")?,
            string_field(reference, "digest")?,
            locator,
            get(source, "ordinal")
                .and_then(Value::as_u64)
                .ok_or_else(|| "source_ordinal_invalid".to_owned())?
        ));
    }
    for edge in array(graph, "edges")? {
        let edge_ref = get(edge, "edge_ref").ok_or_else(|| "edge_ref_missing".to_owned())?;
        let source_ref = get(edge, "source_ref").ok_or_else(|| "source_ref_missing".to_owned())?;
        let target_ref = get(edge, "target_ref").ok_or_else(|| "target_ref_missing".to_owned())?;
        let edge_id = string_field(edge_ref, "id")?;
        let edge_record = identities
            .get(edge_id)
            .ok_or_else(|| format!("missing_edge_identity:{edge_id}"))?;
        let payload = get(edge_record, "canonical_payload")
            .ok_or_else(|| format!("missing_edge_payload:{edge_id}"))?;
        let edge_type = string_field(edge, "display_label")?;
        let source_id = string_field(source_ref, "id")?;
        let target_id = string_field(target_ref, "id")?;
        let arrow = if matches!(edge_type, "routing" | "parallel") {
            "-.->"
        } else {
            "-->"
        };
        lines.push(format!(
            "  %% edge id={edge_id} digest={} type={edge_type} source={source_id} source_digest={} target={target_id} target_digest={} order={}",
            string_field(edge_ref, "digest")?,
            string_field(source_ref, "digest")?,
            string_field(target_ref, "digest")?,
            get(payload, "order")
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("edge_order_invalid:{edge_id}"))?
        ));
        lines.push(format!(
            "  {} {arrow}|\"{}\"| {}",
            safe_mermaid_id(source_id),
            rendered_edge_label(edge, payload)?,
            safe_mermaid_id(target_id)
        ));
    }
    lines.extend([
        "  %% Edge legend: solid = prerequisite, successor, order, invocation, tool-resolution; dashed = routing, parallel.".to_owned(),
        "```".to_owned(),
        String::new(),
        "## Edge legend".to_owned(),
        String::new(),
        "- `prerequisite`, `successor`, `order`, `invocation`, and `tool-resolution`: solid directed edges.".to_owned(),
        "- `routing` and `parallel`: dashed directed edges.".to_owned(),
        String::new(),
        format!("Graph digest: `{}`.", string_field(graph, "graph_digest")?),
        String::new(),
    ]);
    Ok(lines.join("\n"))
}
