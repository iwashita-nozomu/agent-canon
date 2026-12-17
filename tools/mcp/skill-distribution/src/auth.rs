// @dependency-start
// contract implementation
// responsibility Exposes MCP protected-resource metadata and validates OAuth bearer tokens through an introspection endpoint.
// upstream design ../../../documents/design/rust-agent-tool-migration.md Rust-only implementation boundary
// downstream implementation main.rs guards non-loopback MCP requests
// @dependency-end

use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use reqwest::Client;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Clone)]
pub struct OAuthConfig {
    pub issuer: String,
    pub resource: String,
    pub metadata_url: String,
    pub introspection_url: String,
    pub client_id: String,
    pub client_secret: String,
    pub required_scope: String,
}

#[derive(Clone)]
pub struct OAuthIntrospector {
    config: OAuthConfig,
    client: Client,
}

#[derive(Debug)]
enum TokenStatus {
    Valid,
    Invalid,
    InsufficientScope,
    Unavailable,
}

#[derive(Deserialize)]
struct IntrospectionResponse {
    #[serde(default)]
    active: bool,
    scope: Option<String>,
    aud: Option<Value>,
    exp: Option<i64>,
    iss: Option<String>,
}

impl OAuthIntrospector {
    pub fn new(config: OAuthConfig) -> Result<Self, String> {
        let client = Client::builder()
            .build()
            .map_err(|_| "oauth_http_client_unavailable".to_owned())?;
        Ok(Self { config, client })
    }

    pub fn metadata(&self) -> Value {
        json!({
            "resource": self.config.resource,
            "authorization_servers": [self.config.issuer],
            "scopes_supported": [self.config.required_scope],
            "bearer_methods_supported": ["header"]
        })
    }

    async fn validate_token(&self, token: &str) -> TokenStatus {
        let response = match self
            .client
            .post(&self.config.introspection_url)
            .basic_auth(&self.config.client_id, Some(&self.config.client_secret))
            .form(&[("token", token)])
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => response,
            _ => return TokenStatus::Unavailable,
        };
        let Ok(result) = response.json::<IntrospectionResponse>().await else {
            return TokenStatus::Unavailable;
        };
        if !result.active
            || !audience_contains(result.aud.as_ref(), &self.config.resource)
            || result.exp.is_some_and(|expires| expires <= unix_seconds())
            || result
                .iss
                .as_deref()
                .is_some_and(|issuer| issuer != self.config.issuer)
        {
            return TokenStatus::Invalid;
        }
        let scopes: Vec<&str> = result
            .scope
            .as_deref()
            .unwrap_or_default()
            .split_ascii_whitespace()
            .collect();
        if !scopes.contains(&self.config.required_scope.as_str()) {
            return TokenStatus::InsufficientScope;
        }
        TokenStatus::Valid
    }
}

pub async fn protected_resource_metadata(
    State(introspector): State<Arc<OAuthIntrospector>>,
) -> Json<Value> {
    Json(introspector.metadata())
}

pub async fn authenticate(
    State(introspector): State<Arc<OAuthIntrospector>>,
    request: Request<Body>,
    next: Next,
) -> Response {
    if request.uri().path() == "/.well-known/oauth-protected-resource" {
        return next.run(request).await;
    }
    let Some(token) = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .filter(|value| !value.is_empty())
    else {
        return unauthorized(&introspector);
    };
    match introspector.validate_token(token).await {
        TokenStatus::Valid => next.run(request).await,
        TokenStatus::Invalid => unauthorized(&introspector),
        TokenStatus::InsufficientScope => (
            StatusCode::FORBIDDEN,
            [(
                header::WWW_AUTHENTICATE,
                format!("Bearer scope=\"{}\"", introspector.config.required_scope),
            )],
            "insufficient_scope",
        )
            .into_response(),
        TokenStatus::Unavailable => (
            StatusCode::SERVICE_UNAVAILABLE,
            "oauth_introspection_unavailable",
        )
            .into_response(),
    }
}

fn unauthorized(introspector: &OAuthIntrospector) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(
            header::WWW_AUTHENTICATE,
            format!(
                "Bearer resource_metadata=\"{}\", scope=\"{}\"",
                introspector.config.metadata_url, introspector.config.required_scope
            ),
        )],
        "invalid_or_missing_token",
    )
        .into_response()
}

fn audience_contains(audience: Option<&Value>, expected: &str) -> bool {
    match audience {
        Some(Value::String(value)) => value == expected,
        Some(Value::Array(values)) => values.iter().any(|value| value.as_str() == Some(expected)),
        _ => false,
    }
}

fn unix_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs().min(i64::MAX as u64) as i64)
        .unwrap_or(0)
}

pub fn config_from_env() -> Result<Option<OAuthConfig>, String> {
    let names = [
        "AGENT_CANON_MCP_OAUTH_ISSUER",
        "AGENT_CANON_MCP_OAUTH_RESOURCE",
        "AGENT_CANON_MCP_OAUTH_METADATA_URL",
        "AGENT_CANON_MCP_OAUTH_INTROSPECTION_URL",
        "AGENT_CANON_MCP_OAUTH_CLIENT_ID",
        "AGENT_CANON_MCP_OAUTH_CLIENT_SECRET",
    ];
    let values: Vec<Option<String>> = names.iter().map(|name| std::env::var(name).ok()).collect();
    if values.iter().all(Option::is_none) {
        return Ok(None);
    }
    if values.iter().any(Option::is_none) {
        return Err("oauth_configuration_incomplete".to_owned());
    }
    let mut values = values.into_iter().map(Option::unwrap);
    let config = OAuthConfig {
        issuer: values.next().expect("known length"),
        resource: values.next().expect("known length"),
        metadata_url: values.next().expect("known length"),
        introspection_url: values.next().expect("known length"),
        client_id: values.next().expect("known length"),
        client_secret: values.next().expect("known length"),
        required_scope: std::env::var("AGENT_CANON_MCP_OAUTH_SCOPE")
            .unwrap_or_else(|_| "mcp:read".to_owned()),
    };
    if [
        &config.issuer,
        &config.resource,
        &config.metadata_url,
        &config.introspection_url,
    ]
    .iter()
    .any(|url| !url.starts_with("https://"))
        || config.client_id.is_empty()
        || config.client_secret.is_empty()
        || config.required_scope.is_empty()
    {
        return Err("oauth_configuration_invalid".to_owned());
    }
    Ok(Some(config))
}

#[cfg(test)]
mod tests {
    use super::audience_contains;
    use serde_json::json;

    #[test]
    fn audience_must_match_the_mcp_resource_exactly() {
        assert!(audience_contains(
            Some(&json!("https://canon.example/mcp")),
            "https://canon.example/mcp"
        ));
        assert!(audience_contains(
            Some(&json!(["other", "https://canon.example/mcp"])),
            "https://canon.example/mcp"
        ));
        assert!(!audience_contains(
            Some(&json!("https://canon.example")),
            "https://canon.example/mcp"
        ));
        assert!(!audience_contains(None, "https://canon.example/mcp"));
    }
}
