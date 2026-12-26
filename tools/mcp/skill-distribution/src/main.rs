// @dependency-start
// contract implementation
// responsibility Configures the optional Rust Skill MCP server, OAuth guard, and source refresh loop.
// upstream implementation auth.rs provides OAuth resource validation
// upstream implementation server.rs provides read-only MCP operations
// upstream implementation source.rs provides commit-pinned source loading
// upstream implementation state.rs owns active snapshot and update status
// downstream design README.md documents configuration and current provider boundary
// @dependency-end

mod auth;
mod server;
mod source;
mod state;

use std::{
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use axum::{middleware, routing::get, Router};
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use tokio::net::TcpListener;

use crate::{
    auth::{authenticate, config_from_env, protected_resource_metadata, OAuthIntrospector},
    server::SkillMcpServer,
    state::{SharedState, DEFAULT_POLL_SECONDS},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source_root = required_path("AGENT_CANON_SKILL_MCP_SOURCE_ROOT")?;
    let allowlist_path = required_path("AGENT_CANON_SKILL_MCP_ALLOWLIST")?;
    let source_ref = std::env::var("AGENT_CANON_SKILL_MCP_SOURCE_REF")
        .unwrap_or_else(|_| "refs/remotes/origin/main".to_owned());
    let state = Arc::new(SharedState::load(
        &source_root,
        source_ref,
        &allowlist_path,
        max_stale_seconds()?,
    )?);
    let auth = config_from_env()?.map(OAuthIntrospector::new).transpose()?;
    let bind_address = std::env::var("AGENT_CANON_SKILL_MCP_BIND")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_owned())
        .parse::<SocketAddr>()?;
    let configured_hosts = comma_list("AGENT_CANON_SKILL_MCP_ALLOWED_HOSTS");
    let allowed_hosts = if configured_hosts.is_empty() && bind_address.ip().is_loopback() {
        vec![
            "localhost".to_owned(),
            "127.0.0.1".to_owned(),
            "::1".to_owned(),
        ]
    } else {
        configured_hosts
    };
    let allowed_origins = comma_list("AGENT_CANON_SKILL_MCP_ALLOWED_ORIGINS");
    validate_network_config(
        bind_address,
        auth.is_some(),
        &allowed_hosts,
        &allowed_origins,
    )?;

    let server = SkillMcpServer::new(state.clone());
    let http_config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(64 * 1024)
        .with_allowed_hosts(allowed_hosts)
        .with_allowed_origins(allowed_origins)
        .enforce_origin_validation();
    let mcp_service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        http_config,
    );
    let app = build_router(mcp_service, auth)?;
    spawn_refresh_loop(state.clone(), poll_interval()?);

    let listener = TcpListener::bind(bind_address).await?;
    eprintln!(
        "agent-canon-skill-mcp listening on {bind_address} at revision {}",
        state.status().active_revision
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn build_router<M>(
    mcp_service: M,
    auth: Option<OAuthIntrospector>,
) -> Result<Router, Box<dyn std::error::Error>>
where
    M: tower::Service<axum::http::Request<axum::body::Body>, Error = std::convert::Infallible>
        + Clone
        + Send
        + Sync
        + 'static,
    M::Future: Send + 'static,
    M::Response: axum::response::IntoResponse,
{
    let Some(auth) = auth else {
        return Ok(Router::new().route_service("/mcp", mcp_service));
    };
    let auth = Arc::new(auth);
    Ok(Router::new()
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource_metadata),
        )
        .route_service("/mcp", mcp_service)
        .layer(middleware::from_fn_with_state(auth.clone(), authenticate))
        .with_state(auth))
}

fn spawn_refresh_loop(state: Arc<SharedState>, interval: Duration) {
    tokio::spawn(async move {
        // The initial snapshot is already loaded. Never queue catch-up refreshes.
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        ticker.tick().await;
        loop {
            ticker.tick().await;
            let refresh_state = state.clone();
            let result = tokio::task::spawn_blocking(move || refresh_state.refresh()).await;
            match result {
                Ok(Ok(true)) => eprintln!(
                    "agent-canon-skill-mcp activated revision {}",
                    state.status().active_revision
                ),
                Ok(Ok(false)) => {}
                Ok(Err(error)) => {
                    let code = error.split(':').next().unwrap_or("update_failed");
                    eprintln!("agent-canon-skill-mcp update failed: {code}");
                }
                Err(_) => eprintln!("agent-canon-skill-mcp update task failed"),
            }
        }
    });
}

fn validate_network_config(
    bind_address: SocketAddr,
    has_oauth: bool,
    allowed_hosts: &[String],
    allowed_origins: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let loopback = match bind_address.ip() {
        IpAddr::V4(address) => address.is_loopback(),
        IpAddr::V6(address) => address.is_loopback(),
    };
    if !loopback && !has_oauth {
        return Err("non-loopback MCP binding requires OAuth introspection configuration".into());
    }
    if !loopback && (allowed_hosts.is_empty() || allowed_origins.is_empty()) {
        return Err("non-loopback MCP binding requires explicit host and origin allowlists".into());
    }
    if has_oauth
        && !allowed_hosts
            .iter()
            .any(|host| host != "localhost" && host != "127.0.0.1" && host != "::1")
    {
        return Err("OAuth MCP binding requires an explicit deployment hostname".into());
    }
    Ok(())
}

fn required_path(name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    std::env::var_os(name)
        .map(PathBuf::from)
        .filter(|value| !value.as_os_str().is_empty())
        .ok_or_else(|| format!("missing required environment variable {name}").into())
}

fn comma_list(name: &str) -> Vec<String> {
    std::env::var(name)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

fn poll_interval() -> Result<Duration, Box<dyn std::error::Error>> {
    let seconds = std::env::var("AGENT_CANON_SKILL_MCP_POLL_SECONDS")
        .ok()
        .map(|value| value.parse::<u64>())
        .transpose()?
        .unwrap_or(DEFAULT_POLL_SECONDS);
    if seconds == 0 {
        return Err("AGENT_CANON_SKILL_MCP_POLL_SECONDS must be positive".into());
    }
    Ok(Duration::from_secs(seconds))
}

fn max_stale_seconds() -> Result<u64, Box<dyn std::error::Error>> {
    let seconds = std::env::var("AGENT_CANON_SKILL_MCP_MAX_STALE_SECONDS")
        .ok()
        .map(|value| value.parse::<u64>())
        .transpose()?
        .unwrap_or(state::DEFAULT_MAX_STALE_SECONDS);
    if seconds == 0 {
        return Err("AGENT_CANON_SKILL_MCP_MAX_STALE_SECONDS must be positive".into());
    }
    Ok(seconds)
}
