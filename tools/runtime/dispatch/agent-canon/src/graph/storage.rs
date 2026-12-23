// @dependency-start
// contract implementation
// responsibility Owns the Graph DSL Core SQLite schema and persisted-Graph validation.
// upstream design ../../../../../../documents/structured-analysis/graph-dsl.md Graph DSL Core
// downstream implementation ../graph.rs stages, validates, and reads back persisted graph artifacts
// @dependency-end

use rusqlite::Connection;
use serde_json::Value;
use std::collections::BTreeSet;

const REGISTERED_GRAPH_LAYERS: &[&str] = &[
    "source",
    "form",
    "prose",
    "concept",
    "discourse",
    "argument",
    "evidence",
    "presentation",
    "projection",
    "diagnostics",
    "edit-operation",
    "artifact",
    "document-canon",
    "deps",
    "code",
    "report",
    "algorithm",
    "proof",
];
const KNOWN_ORDER_KINDS: &[&str] = &[
    "",
    "hard",
    "hard_before",
    "adjacency_preferred",
    "preferred",
    "none",
];
const DIAGNOSTIC_SEVERITIES: &[&str] = &["blocker", "warn", "info"];

#[derive(Debug)]
struct GraphContractFinding {
    severity: String,
    rule: String,
    location: String,
    message: String,
}

fn validate_graph_contract(connection: &Connection) -> rusqlite::Result<Vec<GraphContractFinding>> {
    let mut findings = Vec::new();
    validate_required_table(
        connection,
        "documents",
        &["id", "path", "title", "kind", "created_at"],
        &mut findings,
    )?;
    validate_required_table(
        connection,
        "nodes",
        &[
            "id",
            "document_id",
            "layer",
            "kind",
            "label",
            "text",
            "source_start",
            "source_end",
            "confidence",
            "payload_json",
        ],
        &mut findings,
    )?;
    validate_required_table(
        connection,
        "edges",
        &[
            "id",
            "layer",
            "kind",
            "from_node_id",
            "to_node_id",
            "order_kind",
            "confidence",
            "evidence_node_id",
            "payload_json",
        ],
        &mut findings,
    )?;
    validate_required_table(
        connection,
        "diagnostics",
        &[
            "id",
            "layer",
            "target_node_id",
            "target_edge_id",
            "severity",
            "rule",
            "message",
            "suggested_action_json",
            "payload_json",
        ],
        &mut findings,
    )?;
    validate_required_table(connection, "metadata", &["key", "value"], &mut findings)?;
    let node_table_ready = table_has_required_columns(
        connection,
        "nodes",
        &[
            "id",
            "document_id",
            "layer",
            "kind",
            "label",
            "text",
            "source_start",
            "source_end",
            "confidence",
            "payload_json",
        ],
    )?;
    let edge_table_ready = table_has_required_columns(
        connection,
        "edges",
        &[
            "id",
            "layer",
            "kind",
            "from_node_id",
            "to_node_id",
            "order_kind",
            "confidence",
            "evidence_node_id",
            "payload_json",
        ],
    )?;
    let diagnostic_table_ready = table_has_required_columns(
        connection,
        "diagnostics",
        &[
            "id",
            "layer",
            "target_node_id",
            "target_edge_id",
            "severity",
            "rule",
            "message",
            "suggested_action_json",
            "payload_json",
        ],
    )?;
    if node_table_ready {
        validate_node_rows(connection, &mut findings)?;
    }
    if edge_table_ready {
        validate_edge_rows(connection, &mut findings)?;
    }
    if diagnostic_table_ready {
        validate_diagnostic_rows(connection, &mut findings)?;
    }
    Ok(findings)
}

fn validate_required_table(
    connection: &Connection,
    table: &str,
    required_columns: &[&str],
    findings: &mut Vec<GraphContractFinding>,
) -> rusqlite::Result<()> {
    let Some(columns) = table_columns(connection, table)? else {
        findings.push(graph_contract_finding(
            "blocker",
            "missing_required_table",
            format!("table:{table}"),
            format!("Graph contract table `{table}` is missing."),
        ));
        return Ok(());
    };
    for column in required_columns {
        if !columns.contains(*column) {
            findings.push(graph_contract_finding(
                "blocker",
                "missing_required_column",
                format!("table:{table}.{column}"),
                format!("Graph contract table `{table}` is missing column `{column}`."),
            ));
        }
    }
    Ok(())
}

fn table_has_required_columns(
    connection: &Connection,
    table: &str,
    required_columns: &[&str],
) -> rusqlite::Result<bool> {
    let Some(columns) = table_columns(connection, table)? else {
        return Ok(false);
    };
    Ok(required_columns
        .iter()
        .all(|column| columns.contains(*column)))
}

fn table_columns(
    connection: &Connection,
    table: &str,
) -> rusqlite::Result<Option<BTreeSet<String>>> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns: rusqlite::Result<BTreeSet<_>> = statement
        .query_map([], |row| row.get::<_, String>(1))?
        .collect();
    let columns = columns?;
    if columns.is_empty() {
        Ok(None)
    } else {
        Ok(Some(columns))
    }
}

fn validate_node_rows(
    connection: &Connection,
    findings: &mut Vec<GraphContractFinding>,
) -> rusqlite::Result<()> {
    let document_ids = string_set_query(connection, "SELECT id FROM documents")?;
    let mut statement =
        connection.prepare("SELECT id, document_id, layer, confidence, payload_json FROM nodes")?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, f64>(3)?,
            row.get::<_, String>(4)?,
        ))
    })?;
    for row in rows {
        let (id, document_id, layer, confidence, payload_json) = row?;
        if id.trim().is_empty() {
            findings.push(graph_contract_finding(
                "blocker",
                "empty_node_id",
                "nodes:<empty>",
                "A node row has an empty id.",
            ));
        }
        if !document_ids.contains(&document_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "missing_document_reference",
                format!("nodes:{id}.document_id"),
                format!("Node `{id}` references missing document `{document_id}`."),
            ));
        }
        if !is_registered_graph_layer(&layer) {
            findings.push(graph_contract_finding(
                "warn",
                "unknown_layer",
                format!("nodes:{id}.layer"),
                format!("Node `{id}` uses unregistered layer `{layer}`."),
            ));
        }
        if !(0.0..=1.0).contains(&confidence) {
            findings.push(graph_contract_finding(
                "warn",
                "invalid_confidence",
                format!("nodes:{id}.confidence"),
                format!("Node `{id}` confidence `{confidence}` is outside [0.0, 1.0]."),
            ));
        }
        validate_payload_json("node", &id, "payload_json", &payload_json, findings);
    }
    Ok(())
}

fn validate_edge_rows(
    connection: &Connection,
    findings: &mut Vec<GraphContractFinding>,
) -> rusqlite::Result<()> {
    let node_ids = string_set_query(connection, "SELECT id FROM nodes")?;
    let mut statement = connection.prepare(
        "SELECT id, layer, from_node_id, to_node_id, order_kind, confidence, COALESCE(evidence_node_id, ''), payload_json FROM edges",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, f64>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;
    for row in rows {
        let (
            id,
            layer,
            from_node_id,
            to_node_id,
            order_kind,
            confidence,
            evidence_node_id,
            payload_json,
        ) = row?;
        if !is_registered_graph_layer(&layer) {
            findings.push(graph_contract_finding(
                "warn",
                "unknown_layer",
                format!("edges:{id}.layer"),
                format!("Edge `{id}` uses unregistered layer `{layer}`."),
            ));
        }
        if !node_ids.contains(&from_node_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "broken_edge_endpoint",
                format!("edges:{id}.from_node_id"),
                format!("Edge `{id}` references missing from_node_id `{from_node_id}`."),
            ));
        }
        if !node_ids.contains(&to_node_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "broken_edge_endpoint",
                format!("edges:{id}.to_node_id"),
                format!("Edge `{id}` references missing to_node_id `{to_node_id}`."),
            ));
        }
        if !evidence_node_id.is_empty() && !node_ids.contains(&evidence_node_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "missing_evidence_node",
                format!("edges:{id}.evidence_node_id"),
                format!("Edge `{id}` references missing evidence_node_id `{evidence_node_id}`."),
            ));
        }
        if !KNOWN_ORDER_KINDS.contains(&order_kind.as_str()) {
            findings.push(graph_contract_finding(
                "warn",
                "unknown_order_kind",
                format!("edges:{id}.order_kind"),
                format!("Edge `{id}` uses order_kind `{order_kind}` outside the core registry."),
            ));
        }
        if !(0.0..=1.0).contains(&confidence) {
            findings.push(graph_contract_finding(
                "warn",
                "invalid_confidence",
                format!("edges:{id}.confidence"),
                format!("Edge `{id}` confidence `{confidence}` is outside [0.0, 1.0]."),
            ));
        }
        validate_payload_json("edge", &id, "payload_json", &payload_json, findings);
    }
    Ok(())
}

fn validate_diagnostic_rows(
    connection: &Connection,
    findings: &mut Vec<GraphContractFinding>,
) -> rusqlite::Result<()> {
    let node_ids = string_set_query(connection, "SELECT id FROM nodes")?;
    let edge_ids = string_set_query(connection, "SELECT id FROM edges")?;
    let mut statement = connection.prepare(
        "SELECT id, layer, target_node_id, target_edge_id, severity, suggested_action_json, payload_json FROM diagnostics",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
        ))
    })?;
    for row in rows {
        let (
            id,
            layer,
            target_node_id,
            target_edge_id,
            severity,
            suggested_action_json,
            payload_json,
        ) = row?;
        if !is_registered_graph_layer(&layer) {
            findings.push(graph_contract_finding(
                "warn",
                "unknown_layer",
                format!("diagnostics:{id}.layer"),
                format!("Diagnostic `{id}` uses unregistered layer `{layer}`."),
            ));
        }
        if !target_node_id.is_empty() && !node_ids.contains(&target_node_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "invalid_diagnostic_target",
                format!("diagnostics:{id}.target_node_id"),
                format!("Diagnostic `{id}` references missing target_node_id `{target_node_id}`."),
            ));
        }
        if !target_edge_id.is_empty() && !edge_ids.contains(&target_edge_id) {
            findings.push(graph_contract_finding(
                "blocker",
                "invalid_diagnostic_target",
                format!("diagnostics:{id}.target_edge_id"),
                format!("Diagnostic `{id}` references missing target_edge_id `{target_edge_id}`."),
            ));
        }
        if !DIAGNOSTIC_SEVERITIES.contains(&severity.as_str()) {
            findings.push(graph_contract_finding(
                "blocker",
                "unknown_diagnostic_severity",
                format!("diagnostics:{id}.severity"),
                format!("Diagnostic `{id}` uses severity `{severity}`."),
            ));
        }
        validate_suggested_action_json(
            "diagnostic",
            &id,
            "suggested_action_json",
            &suggested_action_json,
            findings,
        );
        validate_payload_json("diagnostic", &id, "payload_json", &payload_json, findings);
    }
    Ok(())
}

fn string_set_query(connection: &Connection, sql: &str) -> rusqlite::Result<BTreeSet<String>> {
    let mut statement = connection.prepare(sql)?;
    let values: rusqlite::Result<BTreeSet<_>> = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect();
    values
}

fn validate_payload_json(
    row_kind: &str,
    id: &str,
    field: &str,
    text: &str,
    findings: &mut Vec<GraphContractFinding>,
) {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(_)) => {}
        Ok(_) => findings.push(graph_contract_finding(
            "blocker",
            "invalid_payload_json",
            format!("{row_kind}s:{id}.{field}"),
            format!("{row_kind} `{id}` field `{field}` must be a JSON object."),
        )),
        Err(error) => findings.push(graph_contract_finding(
            "blocker",
            "invalid_payload_json",
            format!("{row_kind}s:{id}.{field}"),
            format!("{row_kind} `{id}` field `{field}` is invalid JSON: {error}."),
        )),
    }
}

fn validate_suggested_action_json(
    row_kind: &str,
    id: &str,
    field: &str,
    text: &str,
    findings: &mut Vec<GraphContractFinding>,
) {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(_)) => {}
        Ok(_) => findings.push(graph_contract_finding(
            "blocker",
            "invalid_suggested_action_json",
            format!("{row_kind}s:{id}.{field}"),
            format!("{row_kind} `{id}` field `{field}` must be a JSON object."),
        )),
        Err(error) => findings.push(graph_contract_finding(
            "blocker",
            "invalid_suggested_action_json",
            format!("{row_kind}s:{id}.{field}"),
            format!("{row_kind} `{id}` field `{field}` is invalid JSON: {error}."),
        )),
    }
}

fn is_registered_graph_layer(layer: &str) -> bool {
    REGISTERED_GRAPH_LAYERS.contains(&layer) || layer.starts_with("adapter:")
}

fn graph_contract_finding(
    severity: &str,
    rule: &str,
    location: impl Into<String>,
    message: impl Into<String>,
) -> GraphContractFinding {
    GraphContractFinding {
        severity: severity.to_string(),
        rule: rule.to_string(),
        location: location.into(),
        message: message.into(),
    }
}

pub(crate) fn initialize_graph_schema(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS metadata (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS documents (
            id TEXT PRIMARY KEY,
            path TEXT NOT NULL,
            title TEXT NOT NULL,
            kind TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS nodes (
            id TEXT PRIMARY KEY,
            document_id TEXT NOT NULL,
            layer TEXT NOT NULL,
            kind TEXT NOT NULL,
            label TEXT NOT NULL,
            text TEXT NOT NULL,
            source_start INTEGER NOT NULL,
            source_end INTEGER NOT NULL,
            confidence REAL NOT NULL,
            payload_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS edges (
            id TEXT PRIMARY KEY,
            layer TEXT NOT NULL,
            kind TEXT NOT NULL,
            from_node_id TEXT NOT NULL,
            to_node_id TEXT NOT NULL,
            order_kind TEXT NOT NULL,
            confidence REAL NOT NULL,
            evidence_node_id TEXT,
            payload_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS diagnostics (
            id TEXT PRIMARY KEY,
            layer TEXT NOT NULL,
            target_node_id TEXT NOT NULL,
            target_edge_id TEXT NOT NULL,
            severity TEXT NOT NULL,
            rule TEXT NOT NULL,
            message TEXT NOT NULL,
            suggested_action_json TEXT NOT NULL,
            payload_json TEXT NOT NULL DEFAULT '{}'
        );
        ",
    )
}

pub(crate) fn validate_graph_connection(connection: &Connection) -> rusqlite::Result<()> {
    let findings = validate_graph_contract(connection)?;
    if let Some(finding) = findings.first() {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT),
            Some(format!(
                "{} {} at {}: {}",
                finding.severity, finding.rule, finding.location, finding.message
            )),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn fixture_document(connection: &Connection) -> &'static str {
        connection.execute(
            "INSERT INTO documents VALUES ('doc:fixture', 'fixture.md', 'Fixture', 'fixture', CURRENT_TIMESTAMP)",
            [],
        ).expect("fixture document");
        "doc:fixture"
    }

    #[test]
    fn graph_contract_reports_broken_edge_endpoint() {
        let root = test_root("structured-analysis-broken-edge");
        fs::create_dir_all(&root).expect("mkdir");
        let db = root.join("graph.sqlite");
        let connection = Connection::open(&db).expect("db");
        initialize_graph_schema(&connection).expect("schema");
        let document_id = fixture_document(&connection);
        connection
            .execute(
                "INSERT INTO nodes(id, document_id, layer, kind, label, text, source_start, source_end, confidence, payload_json) VALUES ('node:a', ?, 'artifact', 'file', 'a', 'a', 0, 0, 1.0, '{}')",
                [document_id],
            )
            .expect("node");
        connection
            .execute(
                "INSERT INTO edges(id, layer, kind, from_node_id, to_node_id, order_kind, confidence, evidence_node_id, payload_json) VALUES ('edge:broken', 'artifact', 'contains', 'node:a', 'node:missing', 'hard_before', 1.0, NULL, '{}')",
                [],
            )
            .expect("edge");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings.iter().any(|finding| {
            finding.severity == "blocker" && finding.rule == "broken_edge_endpoint"
        }));
        let error = validate_graph_connection(&connection).unwrap_err();
        assert!(error.to_string().contains("edge:broken"));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn graph_contract_reports_invalid_payload_json() {
        let root = test_root("structured-analysis-invalid-payload");
        fs::create_dir_all(&root).expect("mkdir");
        let db = root.join("graph.sqlite");
        let connection = Connection::open(&db).expect("db");
        initialize_graph_schema(&connection).expect("schema");
        let document_id = fixture_document(&connection);
        connection
            .execute(
                "INSERT INTO nodes(id, document_id, layer, kind, label, text, source_start, source_end, confidence, payload_json) VALUES ('node:a', ?, 'artifact', 'file', 'a', 'a', 0, 0, 1.0, '{')",
                [document_id],
            )
            .expect("node");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings.iter().any(|finding| {
            finding.severity == "blocker" && finding.rule == "invalid_payload_json"
        }));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn graph_contract_reports_missing_required_table() {
        let root = test_root("structured-analysis-missing-table");
        fs::create_dir_all(&root).expect("mkdir");
        let db = root.join("graph.sqlite");
        let connection = Connection::open(&db).expect("db");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings.iter().any(|finding| {
            finding.severity == "blocker" && finding.rule == "missing_required_table"
        }));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn graph_contract_reports_missing_required_column() {
        let root = test_root("structured-analysis-missing-column");
        fs::create_dir_all(&root).expect("mkdir");
        let db = root.join("graph.sqlite");
        let connection = Connection::open(&db).expect("db");
        connection
            .execute_batch(
                "
                CREATE TABLE documents (
                    id TEXT PRIMARY KEY,
                    path TEXT NOT NULL,
                    title TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    created_at TEXT NOT NULL
                );
                CREATE TABLE nodes (
                    id TEXT PRIMARY KEY,
                    document_id TEXT NOT NULL,
                    layer TEXT NOT NULL
                );
                CREATE TABLE edges (
                    id TEXT PRIMARY KEY,
                    layer TEXT NOT NULL,
                    kind TEXT NOT NULL,
                    from_node_id TEXT NOT NULL,
                    to_node_id TEXT NOT NULL,
                    order_kind TEXT NOT NULL,
                    confidence REAL NOT NULL,
                    evidence_node_id TEXT,
                    payload_json TEXT NOT NULL
                );
                CREATE TABLE diagnostics (
                    id TEXT PRIMARY KEY,
                    layer TEXT NOT NULL,
                    target_node_id TEXT NOT NULL,
                    target_edge_id TEXT NOT NULL,
                    severity TEXT NOT NULL,
                    rule TEXT NOT NULL,
                    message TEXT NOT NULL,
                    suggested_action_json TEXT NOT NULL
                );
                CREATE TABLE metadata (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                ",
            )
            .expect("partial schema");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings.iter().any(|finding| {
            finding.severity == "blocker"
                && finding.rule == "missing_required_column"
                && finding.message.contains("payload_json")
        }));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn graph_contract_reports_non_blocker_rules() {
        let root = test_root("structured-analysis-non-blocker-rules");
        fs::create_dir_all(&root).expect("mkdir");
        let db = root.join("graph.sqlite");
        let connection = Connection::open(&db).expect("db");
        initialize_graph_schema(&connection).expect("schema");
        let document_id = fixture_document(&connection);
        connection
            .execute(
                "INSERT INTO nodes(id, document_id, layer, kind, label, text, source_start, source_end, confidence, payload_json) VALUES ('node:a', ?, 'adapter:fixture', 'file', 'a', 'a', 0, 0, 1.2, '{}')",
                [document_id],
            )
            .expect("node");
        connection
            .execute(
                "INSERT INTO edges(id, layer, kind, from_node_id, to_node_id, order_kind, confidence, evidence_node_id, payload_json) VALUES ('edge:a', 'artifact', 'contains', 'node:a', 'node:a', 'weird', 1.0, NULL, '{}')",
                [],
            )
            .expect("edge");
        connection
            .execute(
                "INSERT INTO diagnostics(id, layer, target_node_id, target_edge_id, severity, rule, message, suggested_action_json) VALUES ('diag:a', 'artifact', 'node:a', '', 'debug', 'fixture', 'fixture', '{}')",
                [],
            )
            .expect("diagnostic");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings
            .iter()
            .any(|finding| finding.rule == "invalid_confidence"));
        assert!(findings
            .iter()
            .any(|finding| finding.rule == "unknown_order_kind"));
        assert!(findings.iter().any(|finding| {
            finding.severity == "blocker" && finding.rule == "unknown_diagnostic_severity"
        }));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn diagnostics_schema_defaults_generic_payload_for_non_source_layers() {
        let connection = Connection::open_in_memory().expect("in-memory graph");
        initialize_graph_schema(&connection).expect("schema");
        let document_id = fixture_document(&connection);
        connection
            .execute(
                "INSERT INTO nodes(id, document_id, layer, kind, label, text, source_start, source_end, confidence, payload_json) VALUES ('node:generic', ?, 'artifact', 'file', 'generic', 'generic', 0, 0, 1.0, '{}')",
                [document_id],
            )
            .expect("generic node");
        connection
            .execute(
                "INSERT INTO diagnostics(id, layer, target_node_id, target_edge_id, severity, rule, message, suggested_action_json) VALUES ('diag:generic', 'artifact', 'node:generic', '', 'warn', 'generic', 'generic diagnostic', '{}')",
                [],
            )
            .expect("generic diagnostic");

        let findings = validate_graph_contract(&connection).expect("contract validation");
        assert!(findings.is_empty(), "unexpected findings: {findings:?}");
        let payload: String = connection
            .query_row(
                "SELECT payload_json FROM diagnostics WHERE id='diag:generic'",
                [],
                |row| row.get(0),
            )
            .expect("generic payload");
        assert_eq!(payload, "{}");
    }

    fn test_root(name: &str) -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        std::env::temp_dir().join(format!("{name}-{suffix}"))
    }
}
