use axum::{extract::Request, http::{header, Method}, middleware::Next, response::{IntoResponse, Response}};
use tracing::warn;

use crate::auth::jwt::validate_local_jwt;
use crate::config::AppConfig;
use crate::errors::{AppError, RequestId};
use crate::models::AuthenticatedUser;
use crate::state::AppState;

fn is_public(path: &str, method: &Method) -> bool {
    if matches!(method, &Method::OPTIONS) { return true; }
    if path == "/" || path == "/app.js" || path == "/style.css" || path == "/favicon.ico" || path.starts_with("/static/") {
        return true;
    }
    // Public auth endpoints (login/register/callbacks/inspect). /auth/me requires authentication.
    if matches!(path, "/auth/register" | "/auth/login" | "/auth/logout" | "/auth/token/inspect"
        | "/auth/google/login" | "/auth/google/callback"
        | "/auth/github/login" | "/auth/github/callback"
        | "/auth/auth0/login" | "/auth/auth0/callback") {
        return true;
    }
    if path == "/health" { return true; }
    false
}

fn extract_bearer(req: &Request) -> Option<String> {
    req.headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn extract_cookie_token(req: &Request, cookie_name: &str) -> Option<String> {
    let raw = req.headers().get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let mut kv = part.trim().splitn(2, '=');
        let k = kv.next()?.trim();
        let v = kv.next()?.trim();
        if k == cookie_name { return Some(v.to_string()); }
    }
    None
}

pub async fn require_auth(
    axum::extract::State(state): axum::extract::State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path().to_string();
    let method = request.method().clone();
    if is_public(&path, &method) {
        return next.run(request).await;
    }

    let request_id = request.extensions().get::<RequestId>().cloned().unwrap_or_else(RequestId::new);
    let cfg: &AppConfig = &state.config;

    let token = extract_bearer(&request).or_else(|| extract_cookie_token(&request, &cfg.session_cookie_name));

    if let Some(token) = token {
        match validate_local_jwt(&token, cfg) {
            Ok(claims) => {
                let user = AuthenticatedUser {
                    id: claims.uid,
                    email: claims.email.clone(),
                    name: claims.name.clone(),
                    avatar_url: claims.avatar_url.clone(),
                    role: claims.role.clone(),
                    provider: claims.provider.clone(),
                    provider_subject: claims.sub.clone(),
                };
                request.extensions_mut().insert(user);
                request.extensions_mut().insert(claims);
                return next.run(request).await;
            }
            Err(local_err) => {
                if cfg.auth0_configured() {
                    match crate::auth::auth0::validate_auth0_jwt(&token, cfg, &state.jwks_cache).await {
                        Ok(auth0_claims) => {
                            let role = auth0_claims.get("role").and_then(|v| v.as_str()).unwrap_or("user").to_string();
                            let sub = auth0_claims.get("sub").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                            let email = auth0_claims.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());
                            let name = auth0_claims.get("name").and_then(|v| v.as_str()).map(|s| s.to_string());
                            let avatar_url = auth0_claims.get("picture").or_else(|| auth0_claims.get("avatar_url"))
                                .and_then(|v| v.as_str()).map(|s| s.to_string());
                            let user = AuthenticatedUser { id: 0, email, name, avatar_url, role, provider: "auth0".to_string(), provider_subject: sub };
                            request.extensions_mut().insert(user);
                            request.extensions_mut().insert(auth0_claims);
                            return next.run(request).await;
                        }
                        Err(_auth0_err) => {
                            warn!(request_id=%request_id.0, "token rejected by both local and Auth0 validators");
                            return local_err.with_request_id(&request_id).into_response();
                        }
                    }
                }
                return local_err.with_request_id(&request_id).into_response();
            }
        }
    }

    // Legacy x-api-key support (backward compatibility)
    let api_key = request.headers().get("x-api-key").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if !api_key.is_empty() {
        match api_key.as_str() {
            "pharmacy-admin" => {
                let user = AuthenticatedUser { id: -1, email: None, name: Some("Legacy Admin".into()), avatar_url: None, role: "admin".into(), provider: "api_key".into(), provider_subject: "pharmacy-admin".into() };
                request.extensions_mut().insert(user);
                return next.run(request).await;
            }
            "pharmacy-readonly" => {
                let user = AuthenticatedUser { id: -2, email: None, name: Some("Legacy ReadOnly".into()), avatar_url: None, role: "read_only".into(), provider: "api_key".into(), provider_subject: "pharmacy-readonly".into() };
                request.extensions_mut().insert(user);
                return next.run(request).await;
            }
            _ => {
                return AppError::unauthorized("Invalid credentials.").with_request_id(&request_id).into_response();
            }
        }
    }

    AppError::unauthorized("Authentication required. Provide a Bearer token, a valid session, or an x-api-key.").with_request_id(&request_id).into_response()
}

pub async fn require_admin(request: Request, next: Next) -> Response {
    let request_id = request.extensions().get::<RequestId>().cloned().unwrap_or_else(RequestId::new);
    let user = request.extensions().get::<AuthenticatedUser>().cloned();
    match user {
        Some(u) if u.role == "admin" => next.run(request).await,
        Some(_) => AppError::forbidden("Authenticated user does not have sufficient permissions. Admin role required.").with_request_id(&request_id).into_response(),
        None => AppError::unauthorized("Authentication required.").with_request_id(&request_id).into_response(),
    }
}


