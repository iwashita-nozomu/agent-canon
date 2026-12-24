//! Parse source-owned dependency headers, including lexical root containment.

#[cfg(test)]
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::Path;

#[cfg(test)]
pub(crate) const SOURCE_DIAGNOSTIC_SCHEMA: &str = "agent-canon.source-diagnostic.v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceSpan {
    pub path: String,
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DeclarationIdentity {
    pub direction: String,
    pub kind: String,
    pub target: String,
    pub reason: String,
    pub canonical_declaration: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Diagnostic {
    pub code: String,
    pub message: String,
    pub severity: String,
    pub source_span: SourceSpan,
    pub declaration: DeclarationIdentity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedDependencyLine {
    pub line_number: usize,
    pub line: String,
    pub direction: String,
    pub kind: String,
    pub target: String,
    pub reason: String,
    pub normalized_target: Result<String, TargetPathError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedDependencyHeader {
    pub entries: Vec<(usize, String)>,
    pub declarations: Vec<ParsedDependencyLine>,
    pub diagnostics: Vec<Diagnostic>,
}

fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn hash_text(value: &str) -> String {
    hash_bytes(value.as_bytes())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetPathError {
    Absolute,
    EscapesRoot,
}

fn normalize_relative(path: &Path) -> Result<String, TargetPathError> {
    let mut components: Vec<String> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if components.pop().is_none() {
                    return Err(TargetPathError::EscapesRoot);
                }
            }
            std::path::Component::Normal(value) => {
                components.push(value.to_string_lossy().to_string())
            }
            std::path::Component::RootDir | std::path::Component::Prefix(_) => {
                return Err(TargetPathError::Absolute)
            }
        }
    }
    Ok(components.join("/"))
}

fn resolve_source_relative_target(
    source_path: &str,
    declared_target: &str,
) -> Result<String, TargetPathError> {
    let target = Path::new(declared_target);
    if target.is_absolute() {
        return Err(TargetPathError::Absolute);
    }
    let source_parent = Path::new(source_path).parent().unwrap_or(Path::new("."));
    normalize_relative(&source_parent.join(target))
}

fn normalize_declaration_component(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn invalid_declaration_component(name: &str, line: &str) -> String {
    format!("invalid-{name}:{}", hash_text(line))
}

fn declaration_identity(
    direction: &str,
    kind: &str,
    target: &str,
    reason: &str,
) -> DeclarationIdentity {
    let direction = normalize_declaration_component(direction);
    let kind = normalize_declaration_component(kind);
    let target = normalize_declaration_component(target);
    let reason = normalize_declaration_component(reason);
    let identity_seed = format!("{direction}\0{kind}\0{target}\0{reason}");
    let direction = if direction.is_empty() {
        invalid_declaration_component("direction", &identity_seed)
    } else {
        direction
    };
    let kind = if kind.is_empty() {
        invalid_declaration_component("kind", &identity_seed)
    } else {
        kind
    };
    let target = if target.is_empty() {
        invalid_declaration_component("target", &identity_seed)
    } else {
        target
    };
    let reason = if reason.is_empty() {
        invalid_declaration_component("reason", &identity_seed)
    } else {
        reason
    };
    let canonical_declaration = format!("{direction} {kind} {target} {reason}");
    DeclarationIdentity {
        direction,
        kind,
        target,
        reason,
        canonical_declaration,
    }
}

fn source_span(relative: &str, line_number: usize, line: &str) -> SourceSpan {
    SourceSpan {
        path: relative.to_string(),
        start_line: line_number,
        start_column: 1,
        end_line: line_number,
        end_column: line.len() + 1,
    }
}

fn source_diagnostic(
    code: &str,
    message: String,
    severity: &str,
    span: SourceSpan,
    declaration: DeclarationIdentity,
) -> Diagnostic {
    Diagnostic {
        code: code.to_string(),
        message,
        severity: severity.to_string(),
        source_span: span,
        declaration,
    }
}

#[cfg(test)]
pub(crate) fn diagnostic_identity_json(diagnostic: &Diagnostic) -> serde_json::Value {
    let declaration = &diagnostic.declaration;
    json!({
        "schema": SOURCE_DIAGNOSTIC_SCHEMA,
        "code": diagnostic.code,
        "source": diagnostic.source_span.path,
        "target": declaration.target,
        "declaration": declaration.canonical_declaration,
        "source_span": {
            "path": diagnostic.source_span.path,
            "start_line": diagnostic.source_span.start_line,
            "start_column": diagnostic.source_span.start_column,
            "end_line": diagnostic.source_span.end_line,
            "end_column": diagnostic.source_span.end_column,
        },
        "declaration_components": {
            "direction": declaration.direction,
            "kind": declaration.kind,
            "target": declaration.target,
            "reason": declaration.reason,
        },
    })
}

fn target_path_diagnostic_code(error: TargetPathError) -> &'static str {
    match error {
        TargetPathError::Absolute => "target-absolute",
        TargetPathError::EscapesRoot => "target-escapes-root",
    }
}

fn target_path_diagnostic(
    relative: &str,
    line_number: usize,
    line: &str,
    target: &str,
    error: TargetPathError,
    declaration: DeclarationIdentity,
) -> Diagnostic {
    source_diagnostic(
        target_path_diagnostic_code(error),
        format!("{relative}:{line_number}:{target}"),
        "error",
        source_span(relative, line_number, line),
        declaration,
    )
}

fn dependency_comment_payload<'a>(path: &Path, raw: &'a str) -> Option<&'a str> {
    let trimmed = raw.trim_start();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "md" | "html" | "xml" | "svg") {
        return Some(trimmed.trim());
    }
    if matches!(
        extension.as_str(),
        "rs" | "c" | "cc" | "cpp" | "h" | "hpp" | "js" | "ts"
    ) {
        return trimmed.strip_prefix("//").map(str::trim);
    }
    trimmed.strip_prefix('#').map(str::trim)
}

pub(crate) fn has_dependency_markers(text: &str) -> bool {
    let lines = text.lines().take(80).collect::<Vec<_>>();
    let has_start = lines.iter().any(|line| line.contains("@dependency-start"));
    let has_end = lines.iter().any(|line| line.contains("@dependency-end"));
    has_start && has_end
}

fn manifest_lines(path: &Path, text: &str) -> Vec<(usize, String)> {
    let mut inside = false;
    let mut markup_comment = false;
    let mut ended = false;
    let mut lines = Vec::new();
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    for (index, raw) in text.lines().enumerate().take(80) {
        let raw_trimmed = raw.trim();
        if matches!(extension.as_str(), "md" | "html" | "xml" | "svg") {
            if raw_trimmed == "<!--" {
                markup_comment = true;
                continue;
            }
            if raw_trimmed == "-->" {
                if inside {
                    return Vec::new();
                }
                markup_comment = false;
                continue;
            }
            if !markup_comment {
                continue;
            }
        }
        let Some(trimmed) = dependency_comment_payload(path, raw) else {
            if inside {
                return Vec::new();
            }
            continue;
        };
        if trimmed == "@dependency-start" {
            inside = true;
            continue;
        }
        if trimmed == "@dependency-end" {
            ended = inside;
            break;
        }
        if inside && !trimmed.is_empty() {
            lines.push((index + 1, trimmed.to_string()));
        }
    }
    if inside && ended {
        lines
    } else {
        Vec::new()
    }
}

pub(crate) fn parse_dependency_header(
    relative: &str,
    path: &Path,
    text: &str,
) -> ParsedDependencyHeader {
    let entries = manifest_lines(path, text);
    let mut declarations = Vec::new();
    let mut diagnostics = Vec::new();
    for (line_number, line) in &entries {
        let mut fields = line.split_whitespace();
        let direction = fields.next().unwrap_or_default();
        let kind = fields.next().unwrap_or_default();
        let target = fields.next().unwrap_or_default();
        let reason = fields.collect::<Vec<_>>().join(" ");
        if matches!(direction, "contract" | "responsibility" | "coverage") {
            continue;
        }
        if !matches!(direction, "upstream" | "downstream") {
            diagnostics.push(source_diagnostic(
                "manifest-grammar",
                format!("{relative}:{line_number}:{line}"),
                "error",
                source_span(relative, *line_number, line),
                declaration_identity(direction, kind, target, &reason),
            ));
            continue;
        }
        let valid_kind = matches!(
            kind,
            "design" | "implementation" | "environment" | "reference"
        );
        if !valid_kind || target.is_empty() || reason.is_empty() {
            diagnostics.push(source_diagnostic(
                "manifest-grammar",
                format!("{relative}:{line_number}:{line}"),
                "error",
                source_span(relative, *line_number, line),
                declaration_identity(direction, kind, target, &reason),
            ));
        }
        if target.is_empty() {
            continue;
        }
        let normalized_target = resolve_source_relative_target(relative, target);
        if let Err(error) = &normalized_target {
            diagnostics.push(target_path_diagnostic(
                relative,
                *line_number,
                line,
                target,
                *error,
                declaration_identity(direction, kind, target, &reason),
            ));
        }
        if !valid_kind || reason.is_empty() {
            continue;
        }
        declarations.push(ParsedDependencyLine {
            line_number: *line_number,
            line: line.clone(),
            direction: direction.to_string(),
            kind: kind.to_string(),
            target: target.to_string(),
            reason,
            normalized_target,
        });
    }
    ParsedDependencyHeader {
        entries,
        declarations,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn python_dependency_manifest_requires_line_comments() {
        let docstring = "\"\"\"\n@dependency-start\ncontract implementation\nresponsibility not grammar\n@dependency-end\n\"\"\"\n";
        assert!(manifest_lines(Path::new("tool.py"), docstring).is_empty());

        let comments = "# @dependency-start\n# contract implementation\n# responsibility canonical\n# upstream design docs/spec.md reason\n# @dependency-end\n\"\"\"module docs\"\"\"\n";
        let lines = manifest_lines(Path::new("tool.py"), comments);
        assert_eq!(lines[0].1, "contract implementation");
        assert_eq!(lines[2].1, "upstream design docs/spec.md reason");
    }

    #[test]
    fn rust_dependency_manifest_rejects_block_comment_and_unclosed_block() {
        let block =
            "/*\n * @dependency-start\n * contract implementation\n * @dependency-end\n */\n";
        assert!(manifest_lines(Path::new("tool.rs"), block).is_empty());
        assert!(manifest_lines(
            Path::new("tool.rs"),
            "// @dependency-start\n// contract implementation\n"
        )
        .is_empty());
        assert_eq!(
            manifest_lines(
                Path::new("tool.rs"),
                "// @dependency-start\n// contract implementation\n// @dependency-end\n"
            )[0]
            .1,
            "contract implementation"
        );
    }

    #[test]
    fn dependency_header_comment_forms_ignore_extension_case() {
        let markup = "<!--\n@dependency-start\ncontract implementation\nresponsibility canonical\n@dependency-end\n-->\n";
        let slash = "// @dependency-start\n// contract implementation\n// responsibility canonical\n// @dependency-end\n";
        let hash = "# @dependency-start\n# contract implementation\n# responsibility canonical\n# @dependency-end\n";
        for (extensions, header) in [
            (&["md", "html", "xml", "svg"][..], markup),
            (&["rs", "c", "cc", "cpp", "h", "hpp", "js", "ts"][..], slash),
            (
                &[
                    "bash", "cfg", "css", "py", "rst", "sh", "toml", "txt", "yaml", "yml", "zsh",
                ][..],
                hash,
            ),
        ] {
            for extension in extensions {
                for candidate in [extension.to_string(), extension.to_ascii_uppercase()] {
                    let filename = format!("source.{candidate}");
                    assert!(
                        !manifest_lines(Path::new(&filename), header).is_empty(),
                        "extension={candidate}"
                    );
                }
            }
        }
    }

    #[test]
    fn selected_header_parser_reports_actual_bad_edge_kind_and_escaping_target() {
        let autonomous_path = Path::new("tools/agent/orchestration/autonomous_convergence.py");
        let autonomous = "# @dependency-start\n# contract implementation\n# responsibility Owns autonomous closeout.\n# downstream test ../../../tests/agent_tools/test_distributed_guarantee.py exercises the owner-receipt projection.\n# @dependency-end\n";
        let parsed = parse_dependency_header(
            autonomous_path.to_str().expect("UTF-8 path"),
            autonomous_path,
            autonomous,
        );
        assert_eq!(
            parsed
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_str())
                .collect::<Vec<_>>(),
            vec!["manifest-grammar"]
        );
        assert!(parsed.declarations.is_empty());

        let inventory_path = Path::new("tools/runtime/dispatch/agent-canon/src/fixture_source.rs");
        let inventory = "// @dependency-start\n// contract implementation\n// responsibility Fixture source for malformed dependency edge.\n// downstream test ../../../../../../tests/agent_tools/test_fixture_source.py exercises the source boundary\n// @dependency-end\n";
        let parsed = parse_dependency_header(
            inventory_path.to_str().expect("UTF-8 path"),
            inventory_path,
            inventory,
        );
        assert_eq!(
            parsed
                .diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_str())
                .collect::<Vec<_>>(),
            vec!["manifest-grammar", "target-escapes-root"]
        );
        assert!(parsed.declarations.is_empty());
    }

    #[test]
    fn source_relative_targets_resolve_parent_current_and_bare_sibling() {
        assert_eq!(
            resolve_source_relative_target(
                ".codex/personal/skills/academic-writing/SKILL.md",
                "../../../../agents/canonical/skills.md"
            ),
            Ok("agents/canonical/skills.md".to_string())
        );
        assert_eq!(
            resolve_source_relative_target("documents/design/example.md", "./dependency.md"),
            Ok("documents/design/dependency.md".to_string())
        );
        assert_eq!(
            resolve_source_relative_target("documents/design/example.md", "sibling.md"),
            Ok("documents/design/sibling.md".to_string())
        );
    }

    #[test]
    fn source_relative_targets_reject_absolute_paths_and_root_escape() {
        assert_eq!(
            resolve_source_relative_target("documents/design/example.md", "/README.md"),
            Err(TargetPathError::Absolute)
        );
        assert_eq!(
            target_path_diagnostic_code(TargetPathError::Absolute),
            "target-absolute"
        );
        assert_eq!(
            resolve_source_relative_target("README.md", "../outside.md"),
            Err(TargetPathError::EscapesRoot)
        );
        assert_eq!(
            target_path_diagnostic_code(TargetPathError::EscapesRoot),
            "target-escapes-root"
        );
    }

    #[test]
    fn diagnostic_identity_normalizes_declaration_and_excludes_location_and_message() {
        let declaration = declaration_identity(
            " upstream ",
            " design ",
            "documents/target.md",
            "reason   with   spaces",
        );
        let moved = source_diagnostic(
            "target-unresolved",
            "different:message:format".to_string(),
            "error",
            source_span("documents/source.md", 18, "moved line"),
            declaration_identity(
                "upstream",
                "design",
                "documents/target.md",
                "reason with spaces",
            ),
        );
        let original = source_diagnostic(
            "target-unresolved",
            "documents/source.md:3:documents/target.md".to_string(),
            "error",
            source_span("documents/source.md", 3, "original line"),
            declaration,
        );
        let original_payload = diagnostic_identity_json(&original);
        let moved_payload = diagnostic_identity_json(&moved);
        for field in ["code", "source", "target", "declaration"] {
            assert_eq!(
                original_payload[field], moved_payload[field],
                "field={field}"
            );
        }
        assert_ne!(
            original_payload["source_span"], moved_payload["source_span"],
            "location evidence remains separate from identity"
        );

        let direction_change = declaration_identity(
            "downstream",
            "design",
            "documents/target.md",
            "reason with spaces",
        );
        let kind_change = declaration_identity(
            "upstream",
            "implementation",
            "documents/target.md",
            "reason with spaces",
        );
        let reason_change = declaration_identity(
            "upstream",
            "design",
            "documents/target.md",
            "different reason",
        );
        assert_ne!(
            original.declaration.canonical_declaration,
            direction_change.canonical_declaration
        );
        assert_ne!(
            original.declaration.canonical_declaration,
            kind_change.canonical_declaration
        );
        assert_ne!(
            original.declaration.canonical_declaration,
            reason_change.canonical_declaration
        );
    }

    #[test]
    fn malformed_manifest_diagnostic_has_nonempty_typed_identity() {
        let diagnostic = source_diagnostic(
            "manifest-grammar",
            "source.md:7:upstream design".to_string(),
            "error",
            source_span("source.md", 7, "upstream design"),
            declaration_identity("upstream", "design", "", ""),
        );
        let payload = diagnostic_identity_json(&diagnostic);
        assert_eq!(payload["schema"], SOURCE_DIAGNOSTIC_SCHEMA);
        for field in ["code", "source", "target", "declaration"] {
            assert!(payload[field]
                .as_str()
                .is_some_and(|value| !value.is_empty()));
        }
        for field in ["direction", "kind", "target", "reason"] {
            assert!(payload["declaration_components"][field]
                .as_str()
                .is_some_and(|value| !value.is_empty()));
        }
        assert_eq!(payload["source_span"]["path"], "source.md");
        assert_eq!(payload["source_span"]["start_line"], 7);
    }
}
