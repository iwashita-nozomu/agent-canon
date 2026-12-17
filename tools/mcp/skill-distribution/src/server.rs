// @dependency-start
// contract implementation
// responsibility Implements the read-only AgentCanon MCP tools and revision-qualified resources.
// upstream implementation source.rs builds permitted Skill and resource bytes
// upstream implementation state.rs retains source revisions and stale update state
// downstream implementation main.rs mounts the official MCP Streamable HTTP service
// @dependency-end

use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rmcp::{
    handler::server::{tool::ToolCallContext, wrapper::Parameters},
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, JsonObject, ListResourcesResult,
        ListToolsResult, MetaObject, PaginatedRequestParams, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
        ServerConfig, ToolAnnotations,
    },
    schemars::JsonSchema,
    service::RequestContext,
    tool, tool_router, ErrorData, RoleServer, ServerHandler,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    source::{DistributionSnapshot, SourceDocument},
    state::SharedState,
};

const PAGE_SIZE: u32 = 50;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_CHUNK_BYTES: u64 = 4_096;
const MAX_CHUNK_BYTES: u64 = 65_536;
const MAX_RESOURCE_READ_BYTES: u64 = 65_536;

#[derive(Clone)]
pub struct SkillMcpServer {
    state: Arc<SharedState>,
    router: rmcp::handler::server::tool::ToolRouter<Self>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct PageInput {
    source_revision: Option<String>,
    snapshot_revision: Option<String>,
    offset: Option<u64>,
    limit: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct SearchInput {
    query: String,
    source_revision: Option<String>,
    snapshot_revision: Option<String>,
    offset: Option<u64>,
    limit: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct SkillChunkInput {
    skill_id: String,
    source_revision: Option<String>,
    snapshot_revision: Option<String>,
    offset: Option<u64>,
    max_bytes: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct ResourceChunkInput {
    resource_id: String,
    source_revision: Option<String>,
    snapshot_revision: Option<String>,
    offset: Option<u64>,
    max_bytes: Option<u64>,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct StatusInput {}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct SkillSummary {
    id: String,
    purpose: String,
    canonical_path: String,
    resource_uri: String,
    resource_ids: Vec<String>,
    source_sha256: String,
    size: u64,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct ResourceSummary {
    resource_id: String,
    name: String,
    source_path: String,
    mime_type: String,
    uri: String,
    sha256: String,
    size: u64,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct ToolOutputSchema {
    source_revision: Option<String>,
    snapshot_revision: Option<String>,
    current_revision: Option<String>,
    active_snapshot_revision: Option<String>,
    available: Option<bool>,
    stale: Option<bool>,
    last_error_code: Option<String>,
    last_checked_unix_seconds: Option<u64>,
    max_stale_seconds: Option<u64>,
    stale_since_unix_seconds: Option<u64>,
    total_count: Option<usize>,
    offset: Option<usize>,
    next_offset: Option<usize>,
    skills: Option<Vec<SkillSummary>>,
    resources: Option<Vec<ResourceSummary>>,
    query: Option<String>,
    resource_id: Option<String>,
    resource_uri: Option<String>,
    source_path: Option<String>,
    source_sha256: Option<String>,
    size: Option<u64>,
    byte_start: Option<usize>,
    byte_end: Option<usize>,
    section_eof: Option<bool>,
    file_eof: Option<bool>,
    body: Option<String>,
    error_code: Option<String>,
    message: Option<String>,
}

impl SkillMcpServer {
    pub fn new(state: Arc<SharedState>) -> Self {
        let mut router = Self::tool_router();
        let annotations = ToolAnnotations::new()
            .read_only(true)
            .destructive(false)
            .idempotent(true)
            .open_world(false);
        for route in router.map.values_mut() {
            route.attr.annotations = Some(annotations.clone());
            let schema = rmcp::schemars::schema_for!(ToolOutputSchema);
            let schema =
                serde_json::to_value(schema).expect("tool response schema is serializable");
            let schema: JsonObject =
                serde_json::from_value(schema).expect("tool response schema is a JSON object");
            route.attr.output_schema = Some(Arc::new(schema));
        }
        Self { state, router }
    }

    fn list_skills_result(&self, input: PageInput) -> CallToolResult {
        if continuation_needs_snapshot(input.offset, input.snapshot_revision.as_deref()) {
            return tool_error(
                "snapshot_revision_required:continue this page with snapshotRevision",
            );
        }
        let snapshot = match self.state.snapshot(
            input.source_revision.as_deref(),
            input.snapshot_revision.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => return tool_error(error),
        };
        let status = self.state.status();
        let (start, end) = match page_bounds(input.offset, input.limit, snapshot.skills.len()) {
            Ok(bounds) => bounds,
            Err(error) => return tool_error(error),
        };
        let skills = snapshot.skills[start..end]
            .iter()
            .map(|skill| skill_summary(&snapshot, skill))
            .collect::<Vec<_>>();
        structured(json!({
            "sourceRevision": snapshot.revision,
            "snapshotRevision": snapshot.snapshot_revision,
            "currentRevision": status.active_revision,
            "currentSnapshotRevision": status.active_snapshot_revision,
            "stale": status.stale,
            "lastErrorCode": status.last_error_code,
            "lastCheckedUnixSeconds": status.last_checked_unix_seconds,
            "staleSinceUnixSeconds": status.stale_since_unix_seconds,
            "totalCount": snapshot.skills.len(),
            "offset": start,
            "skills": skills,
            "nextOffset": (end < snapshot.skills.len()).then_some(end),
        }))
    }

    fn search_skills_result(&self, input: SearchInput) -> CallToolResult {
        let query = input.query.trim().to_lowercase();
        if query.is_empty() {
            return tool_error("query_empty:provide a non-empty skill search query");
        }
        if continuation_needs_snapshot(input.offset, input.snapshot_revision.as_deref()) {
            return tool_error(
                "snapshot_revision_required:continue this page with snapshotRevision",
            );
        }
        let snapshot = match self.state.snapshot(
            input.source_revision.as_deref(),
            input.snapshot_revision.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => return tool_error(error),
        };
        let status = self.state.status();
        let matches = snapshot
            .skills
            .iter()
            .filter(|skill| {
                skill.id.to_lowercase().contains(&query)
                    || skill.purpose.to_lowercase().contains(&query)
            })
            .collect::<Vec<_>>();
        let (start, end) = match page_bounds(input.offset, input.limit, matches.len()) {
            Ok(bounds) => bounds,
            Err(error) => return tool_error(error),
        };
        let skills = matches[start..end]
            .iter()
            .map(|skill| skill_summary(&snapshot, skill))
            .collect::<Vec<_>>();
        structured(json!({
            "sourceRevision": snapshot.revision,
            "snapshotRevision": snapshot.snapshot_revision,
            "currentRevision": status.active_revision,
            "currentSnapshotRevision": status.active_snapshot_revision,
            "stale": status.stale,
            "lastErrorCode": status.last_error_code,
            "lastCheckedUnixSeconds": status.last_checked_unix_seconds,
            "staleSinceUnixSeconds": status.stale_since_unix_seconds,
            "query": input.query,
            "totalCount": matches.len(),
            "offset": start,
            "skills": skills,
            "nextOffset": (end < matches.len()).then_some(end),
        }))
    }

    fn get_skill_result(&self, input: SkillChunkInput) -> CallToolResult {
        if continuation_needs_snapshot(input.offset, input.snapshot_revision.as_deref()) {
            return tool_error(
                "snapshot_revision_required:continue this chunk with snapshotRevision",
            );
        }
        let snapshot = match self.state.snapshot(
            input.source_revision.as_deref(),
            input.snapshot_revision.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => return tool_error(error),
        };
        let Some(skill) = snapshot
            .skills
            .iter()
            .find(|skill| skill.id == input.skill_id)
        else {
            return tool_error(format!("skill_not_allowlisted:{}", input.skill_id));
        };
        let Some(document) = snapshot.document(&skill.canonical_resource_id) else {
            return tool_error("snapshot_skill_document_missing");
        };
        self.chunk_result(&snapshot, document, input.offset, input.max_bytes)
    }

    fn get_resource_result(&self, input: ResourceChunkInput) -> CallToolResult {
        if continuation_needs_snapshot(input.offset, input.snapshot_revision.as_deref()) {
            return tool_error(
                "snapshot_revision_required:continue this chunk with snapshotRevision",
            );
        }
        let snapshot = match self.state.snapshot(
            input.source_revision.as_deref(),
            input.snapshot_revision.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => return tool_error(error),
        };
        let Some(document) = snapshot.document(&input.resource_id) else {
            return tool_error(format!("resource_not_allowlisted:{}", input.resource_id));
        };
        self.chunk_result(&snapshot, document, input.offset, input.max_bytes)
    }

    fn chunk_result(
        &self,
        snapshot: &DistributionSnapshot,
        document: &SourceDocument,
        offset: Option<u64>,
        max_bytes: Option<u64>,
    ) -> CallToolResult {
        let offset = offset.unwrap_or(0);
        let max_bytes = max_bytes.unwrap_or(DEFAULT_CHUNK_BYTES);
        if max_bytes == 0 || max_bytes > MAX_CHUNK_BYTES {
            return tool_error(format!("max_bytes_out_of_range:use 1..={MAX_CHUNK_BYTES}"));
        }
        let chunk = match document.chunk(offset, max_bytes) {
            Ok(chunk) => chunk,
            Err(error) => return tool_error(format!("chunk_read_failed:{error}")),
        };
        let status = self.state.status();
        structured(json!({
            "sourceRevision": snapshot.revision,
            "snapshotRevision": snapshot.snapshot_revision,
            "currentRevision": status.active_revision,
            "currentSnapshotRevision": status.active_snapshot_revision,
            "stale": status.stale,
            "lastCheckedUnixSeconds": status.last_checked_unix_seconds,
            "staleSinceUnixSeconds": status.stale_since_unix_seconds,
            "resourceId": document.id,
            "resourceUri": resource_uri(&snapshot.snapshot_revision, &document.id),
            "sourcePath": document.source_path,
            "sourceSha256": document.sha256,
            "size": document.size,
            "byteStart": chunk.byte_start,
            "byteEnd": chunk.byte_end,
            "nextOffset": chunk.next_offset,
            "sectionEof": chunk.section_eof,
            "fileEof": chunk.file_eof,
            "body": chunk.text,
        }))
    }

    fn list_resources_result(&self, input: PageInput) -> CallToolResult {
        if continuation_needs_snapshot(input.offset, input.snapshot_revision.as_deref()) {
            return tool_error(
                "snapshot_revision_required:continue this page with snapshotRevision",
            );
        }
        let snapshot = match self.state.snapshot(
            input.source_revision.as_deref(),
            input.snapshot_revision.as_deref(),
        ) {
            Ok(snapshot) => snapshot,
            Err(error) => return tool_error(error),
        };
        let status = self.state.status();
        let (start, end) = match page_bounds(input.offset, input.limit, snapshot.resources.len()) {
            Ok(bounds) => bounds,
            Err(error) => return tool_error(error),
        };
        let resources = snapshot.resources[start..end]
            .iter()
            .filter_map(|id| snapshot.document(id))
            .map(|document| resource_summary(&snapshot, document))
            .collect::<Vec<_>>();
        structured(json!({
            "sourceRevision": snapshot.revision,
            "snapshotRevision": snapshot.snapshot_revision,
            "currentRevision": status.active_revision,
            "currentSnapshotRevision": status.active_snapshot_revision,
            "stale": status.stale,
            "lastErrorCode": status.last_error_code,
            "lastCheckedUnixSeconds": status.last_checked_unix_seconds,
            "staleSinceUnixSeconds": status.stale_since_unix_seconds,
            "totalCount": snapshot.resources.len(),
            "offset": start,
            "resources": resources,
            "nextOffset": (end < snapshot.resources.len()).then_some(end),
        }))
    }
}

#[tool_router]
impl SkillMcpServer {
    #[tool(
        name = "agentcanon_list_skills",
        description = "List explicitly allowlisted canonical AgentCanon Skills with source and snapshot revisions, hashes, resources, and a stable pagination offset."
    )]
    fn list_skills(&self, Parameters(input): Parameters<PageInput>) -> CallToolResult {
        self.list_skills_result(input)
    }

    #[tool(
        name = "agentcanon_search_skills",
        description = "Search allowlisted canonical AgentCanon Skill IDs and summaries. Continue pages with the returned snapshotRevision."
    )]
    fn search_skills(&self, Parameters(input): Parameters<SearchInput>) -> CallToolResult {
        self.search_skills_result(input)
    }

    #[tool(
        name = "agentcanon_get_skill",
        description = "Read a bounded UTF-8 chunk of an allowlisted canonical Skill. Continue with nextOffset and snapshotRevision; an expired snapshot returns an explicit error."
    )]
    fn get_skill(&self, Parameters(input): Parameters<SkillChunkInput>) -> CallToolResult {
        self.get_skill_result(input)
    }

    #[tool(
        name = "agentcanon_list_resources",
        description = "List only source resources in the explicit allowlist and validated Skill reference closure. Continue with snapshotRevision."
    )]
    fn list_resources(&self, Parameters(input): Parameters<PageInput>) -> CallToolResult {
        self.list_resources_result(input)
    }

    #[tool(
        name = "agentcanon_status",
        description = "Read the source and allowlist snapshot revisions, stale state, and availability without reading Skill contents."
    )]
    fn status(&self, Parameters(_input): Parameters<StatusInput>) -> CallToolResult {
        let status = self.state.status();
        structured(json!({
            "activeRevision": status.active_revision,
            "activeSnapshotRevision": status.active_snapshot_revision,
            "available": status.available,
            "stale": status.stale,
            "maxStaleSeconds": status.max_stale_seconds,
            "lastErrorCode": status.last_error_code,
            "lastCheckedUnixSeconds": status.last_checked_unix_seconds,
            "staleSinceUnixSeconds": status.stale_since_unix_seconds,
        }))
    }

    #[tool(
        name = "agentcanon_get_resource",
        description = "Read a bounded UTF-8 chunk from an allowlisted source resource by opaque resource ID and snapshotRevision, never by an arbitrary filesystem path."
    )]
    fn get_resource(&self, Parameters(input): Parameters<ResourceChunkInput>) -> CallToolResult {
        self.get_resource_result(input)
    }
}

impl ServerHandler for SkillMcpServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
        .with_server_info(rmcp::model::Implementation::new(
            "agent-canon-skill-mcp",
            env!("CARGO_PKG_VERSION"),
        ))
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListToolsResult::with_all_items(self.router.list_all())))
    }

    fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<CallToolResponse, ErrorData>> + Send + '_ {
        async move {
            self.router
                .call(ToolCallContext::new(self, request, context))
                .await
        }
    }

    fn get_tool(&self, name: &str) -> Option<rmcp::model::Tool> {
        self.router.get(name).cloned()
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let (snapshot_revision, offset) =
            match request.as_ref().and_then(|params| params.cursor.as_deref()) {
                Some(cursor) => match decode_cursor(cursor) {
                    Ok(cursor) => (Some(cursor.snapshot_revision), cursor.offset),
                    Err(error) => return Err(ErrorData::invalid_params(error, None)),
                },
                None => (None, 0),
            };
        let snapshot = self
            .state
            .snapshot(None, snapshot_revision.as_deref())
            .map_err(|error| ErrorData::invalid_params(error, None))?;
        let start = usize::try_from(offset)
            .map_err(|_| ErrorData::invalid_params("resource cursor offset invalid", None))?;
        if start > snapshot.resources.len() {
            return Err(ErrorData::invalid_params(
                "resource cursor offset exceeds this revision; restart resources/list",
                None,
            ));
        }
        let end = start
            .saturating_add(PAGE_SIZE as usize)
            .min(snapshot.resources.len());
        let resources = snapshot.resources[start..end]
            .iter()
            .filter_map(|id| snapshot.document(id))
            .map(|document| protocol_resource(&snapshot, document))
            .collect::<Vec<_>>();
        let mut result = ListResourcesResult::with_all_items(resources);
        if end < snapshot.resources.len() {
            result.next_cursor = Some(encode_cursor(&snapshot.snapshot_revision, end as u64));
        }
        result.meta = Some(meta_object(json!({
            "sourceRevision": snapshot.revision,
            "snapshotRevision": snapshot.snapshot_revision,
            "currentRevision": self.state.status().active_revision,
            "currentSnapshotRevision": self.state.status().active_snapshot_revision,
            "stale": self.state.status().stale,
        }))?);
        Ok(result)
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let (snapshot_revision, id) = parse_resource_uri(&request.uri)
            .ok_or_else(|| ErrorData::invalid_params("resource URI is invalid", None))?;
        let snapshot = self
            .state
            .snapshot(None, Some(&snapshot_revision))
            .map_err(|error| ErrorData::invalid_params(error, None))?;
        let document = snapshot
            .document(&id)
            .ok_or_else(|| ErrorData::resource_not_found(request.uri.clone(), None))?;
        if document.size > MAX_RESOURCE_READ_BYTES {
            return Err(ErrorData::invalid_params(
                "resource exceeds inline read limit; use agentcanon_get_skill or agentcanon_get_resource with offset and maxBytes",
                None,
            ));
        }
        if document.bytes().contains(&0) {
            return Err(ErrorData::invalid_params(
                "binary resource cannot be returned as UTF-8 text",
                None,
            ));
        }
        let status = self.state.status();
        let content = ResourceContents::text(document.text(), request.uri.clone())
            .with_mime_type(document.mime_type)
            .with_meta(meta_object(json!({
                "sourceRevision": snapshot.revision,
                "snapshotRevision": snapshot.snapshot_revision,
                "sourcePath": document.source_path,
                "sourceSha256": document.sha256,
                "size": document.size,
                "stale": status.stale,
            }))?);
        Ok(ReadResourceResult::new(vec![content]).into())
    }
}

fn skill_summary(
    snapshot: &DistributionSnapshot,
    skill: &crate::source::SkillSource,
) -> SkillSummary {
    SkillSummary {
        id: skill.id.clone(),
        purpose: skill.purpose.clone(),
        canonical_path: skill.canonical_path.clone(),
        resource_uri: resource_uri(&snapshot.snapshot_revision, &skill.canonical_resource_id),
        resource_ids: skill.resource_ids.clone(),
        source_sha256: skill.source_sha256.clone(),
        size: skill.size,
    }
}

fn resource_summary(snapshot: &DistributionSnapshot, document: &SourceDocument) -> ResourceSummary {
    ResourceSummary {
        resource_id: document.id.clone(),
        name: document.name.clone(),
        source_path: document.source_path.clone(),
        mime_type: document.mime_type.to_owned(),
        uri: resource_uri(&snapshot.snapshot_revision, &document.id),
        sha256: document.sha256.clone(),
        size: document.size,
    }
}

fn protocol_resource(snapshot: &DistributionSnapshot, document: &SourceDocument) -> Resource {
    let uri = resource_uri(&snapshot.snapshot_revision, &document.id);
    Resource::new(uri, document.name.clone())
        .with_description(format!(
            "Allowlisted AgentCanon source at revision {} (sha256 {}).",
            snapshot.snapshot_revision, document.sha256
        ))
        .with_mime_type(document.mime_type)
        .with_size(document.size)
        .with_meta(
            meta_object(json!({
                "sourceRevision": snapshot.revision,
                "snapshotRevision": snapshot.snapshot_revision,
                "sourcePath": document.source_path,
                "sourceSha256": document.sha256,
            }))
            .expect("resource metadata is a JSON object"),
        )
}

fn resource_uri(revision: &str, id: &str) -> String {
    format!("agentcanon://{revision}/{id}")
}

fn parse_resource_uri(uri: &str) -> Option<(String, String)> {
    let value = uri.strip_prefix("agentcanon://")?;
    let (snapshot_revision, id) = value.split_once('/')?;
    if !valid_snapshot_revision(snapshot_revision)
        || !(id.starts_with("skill/") || id.starts_with("resource/"))
    {
        return None;
    }
    Some((snapshot_revision.to_owned(), id.to_owned()))
}

fn valid_snapshot_revision(value: &str) -> bool {
    let Some((source_revision, allowlist_revision)) = value.split_once('.') else {
        return false;
    };
    matches!(source_revision.len(), 40 | 64)
        && source_revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        && allowlist_revision.len() == 64
        && allowlist_revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn page_bounds(
    offset: Option<u64>,
    limit: Option<u32>,
    total: usize,
) -> Result<(usize, usize), String> {
    let offset = usize::try_from(offset.unwrap_or(0)).map_err(|_| "offset_invalid".to_owned())?;
    let limit = limit.unwrap_or(PAGE_SIZE);
    if limit == 0 || limit > MAX_PAGE_SIZE {
        return Err(format!("limit_out_of_range:use 1..={MAX_PAGE_SIZE}"));
    }
    if offset > total {
        return Err("offset_exceeds_result_count".to_owned());
    }
    Ok((offset, offset.saturating_add(limit as usize).min(total)))
}

fn continuation_needs_snapshot(offset: Option<u64>, snapshot_revision: Option<&str>) -> bool {
    offset.is_some_and(|offset| offset > 0) && snapshot_revision.is_none()
}

#[derive(Serialize, Deserialize)]
struct ResourceCursor {
    snapshot_revision: String,
    offset: u64,
}

fn encode_cursor(snapshot_revision: &str, offset: u64) -> String {
    BASE64.encode(
        serde_json::to_vec(&ResourceCursor {
            snapshot_revision: snapshot_revision.to_owned(),
            offset,
        })
        .expect("resource cursor is serializable"),
    )
}

fn decode_cursor(value: &str) -> Result<ResourceCursor, String> {
    let bytes = BASE64
        .decode(value)
        .map_err(|_| "resource cursor encoding invalid".to_owned())?;
    let cursor: ResourceCursor =
        serde_json::from_slice(&bytes).map_err(|_| "resource cursor content invalid".to_owned())?;
    if !valid_snapshot_revision(&cursor.snapshot_revision) {
        return Err("resource cursor revision invalid".to_owned());
    }
    Ok(cursor)
}

fn structured(value: Value) -> CallToolResult {
    CallToolResult::structured(value)
}

fn tool_error(message: impl Into<String>) -> CallToolResult {
    let message = message.into();
    let code = message.split(':').next().unwrap_or("operation_failed");
    CallToolResult::structured_error(json!({
        "errorCode": code,
        "message": message,
    }))
}

fn meta_object(value: Value) -> Result<MetaObject, ErrorData> {
    serde_json::from_value(value)
        .map_err(|_| ErrorData::internal_error("metadata serialization failed", None))
}

#[cfg(test)]
mod tests {
    use super::{
        continuation_needs_snapshot, decode_cursor, encode_cursor, page_bounds, parse_resource_uri,
        resource_uri,
    };

    #[test]
    fn resource_uris_bind_source_revision_and_resource_id() {
        let snapshot_revision = format!(
            "{}.{}",
            "0123456789abcdef0123456789abcdef01234567",
            "abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd"
        );
        let uri = resource_uri(&snapshot_revision, "resource/deadbeef");
        assert_eq!(
            parse_resource_uri(&uri),
            Some((snapshot_revision, "resource/deadbeef".to_owned()))
        );
        assert!(parse_resource_uri("agentcanon://main/skill/x").is_none());
        assert!(parse_resource_uri(
            "agentcanon://0123456789abcdef0123456789abcdef01234567/../../etc/passwd"
        )
        .is_none());
    }

    #[test]
    fn resource_cursors_preserve_revision_and_offset() {
        let snapshot_revision = format!(
            "{}.{}",
            "0123456789abcdef0123456789abcdef01234567",
            "abcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcdefabcd"
        );
        let cursor = decode_cursor(&encode_cursor(&snapshot_revision, 50)).unwrap();
        assert_eq!(cursor.snapshot_revision, snapshot_revision);
        assert_eq!(cursor.offset, 50);
    }

    #[test]
    fn list_pages_have_bounded_sizes_and_offsets() {
        assert_eq!(page_bounds(Some(50), Some(50), 160).unwrap(), (50, 100));
        assert!(page_bounds(Some(0), Some(101), 160).is_err());
        assert!(page_bounds(Some(161), Some(50), 160).is_err());
    }

    #[test]
    fn continued_reads_require_the_allowlist_pinned_snapshot_revision() {
        assert!(continuation_needs_snapshot(Some(100), None));
        assert!(!continuation_needs_snapshot(Some(100), Some("snapshot")));
        assert!(!continuation_needs_snapshot(Some(0), None));
        assert!(!continuation_needs_snapshot(None, None));
    }
}
