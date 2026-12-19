use axum::{extract::{Query, State}, response::{IntoResponse, Redirect, Response}, http::header};
use serde::Deserialize;
use crate::{auth::{oauth::{random_token, sign_state, verify_signed_state, build_cookie}, jwt::generate_local_jwt}, errors::AppError, models::AuthenticatedUser, repositories::user_repo::UserRepo, state::AppState};

const GITHUB_AUTH_URL: &str = "https://github.com/login/oauth/authorize";
const GITHUB_TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const GITHUB_USER_URL: &str = "https://api.github.com/user";
const GITHUB_EMAILS_URL: &str = "https://api.github.com/user/emails";

#[derive(Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub async fn github_login(State(state): State<AppState>) -> Result<Response, AppError> {
    let cfg = &state.config;
    if !cfg.github_configured() {
        return Err(AppError::service_unavailable("GitHub OAuth is not configured. Set GITHUB_CLIENT_ID and GITHUB_CLIENT_SECRET."));
    }
    let csrf = random_token(32);
    UserRepo::save_oauth_state(&state.pool, &csrf, None, "github").await?;
    let signed = sign_state(&cfg.oauth_state_secret, &csrf);
    let scope = urlencoding::encode(&cfg.github_scopes);
    let redirect = urlencoding::encode(&cfg.github_redirect_uri);
    let client_id = urlencoding::encode(&cfg.github_client_id);
    let url = format!("{GITHUB_AUTH_URL}?client_id={client_id}&redirect_uri={redirect}&scope={scope}&state={}", urlencoding::encode(&signed));
    Ok(Redirect::temporary(&url).into_response())
}

#[derive(Deserialize)]
struct GitHubTokenResponse { access_token: String, #[allow(dead_code)] token_type: Option<String> }
#[derive(Deserialize)]
struct GitHubUser { id: i64, login: String, name: Option<String>, email: Option<String>, avatar_url: Option<String> }
#[derive(Deserialize)]
struct GitHubEmail { email: String, primary: bool, verified: bool }

pub async fn github_callback(State(state): State<AppState>, Query(q): Query<OAuthCallbackQuery>) -> Result<Response, AppError> {
    let cfg = &state.config;
    if let Some(err) = q.error { return Err(AppError::unauthorized(format!("GitHub OAuth error: {err}"))); }
    let code = q.code.ok_or_else(|| AppError::validation("Missing code parameter."))?;
    let signed_state = q.state.ok_or_else(|| AppError::validation("Missing state parameter."))?;
    let csrf = verify_signed_state(&cfg.oauth_state_secret, &signed_state)
        .ok_or_else(|| AppError::unauthorized("Invalid OAuth state signature."))?;
    let _consumed = UserRepo::consume_oauth_state(&state.pool, &csrf, "github").await?
        .ok_or_else(|| AppError::unauthorized("OAuth state is invalid or expired."))?;

    let client = reqwest::Client::new();
    // Exchange code for access token
    let token_res = client.post(GITHUB_TOKEN_URL)
        .header("Accept", "application/json")
        .form(&[
            ("client_id", cfg.github_client_id.as_str()),
            ("client_secret", cfg.github_client_secret.as_str()),
            ("code", code.as_str()),
            ("redirect_uri", cfg.github_redirect_uri.as_str()),
        ])
        .send().await.map_err(|e| AppError::bad_gateway("Failed to exchange GitHub authorization code.").with_details(e.to_string()))?;
    if !token_res.status().is_success() {
        let body = token_res.text().await.unwrap_or_default();
        return Err(AppError::bad_gateway("GitHub token exchange failed.").with_details(body));
    }
    let token: GitHubTokenResponse = token_res.json().await.map_err(|e| AppError::bad_gateway("Invalid GitHub token response.").with_details(e.to_string()))?;

    // Fetch profile
    let user_res = client.get(GITHUB_USER_URL)
        .header("Authorization", format!("Bearer {}", token.access_token))
        .header("User-Agent", "pharmacy-rust-tx")
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(|e| AppError::bad_gateway("Failed to fetch GitHub profile.").with_details(e.to_string()))?;
    let gh_user: GitHubUser = user_res.json().await.map_err(|e| AppError::bad_gateway("Invalid GitHub user response.").with_details(e.to_string()))?;

    // Email may be private; fetch /user/emails
    let email = match gh_user.email.clone() {
        Some(e) if !e.is_empty() => Some(e),
        _ => fetch_primary_email(&client, &token.access_token).await.unwrap_or(None),
    };

    let subject = gh_user.id.to_string();
    let display_name = gh_user.name.clone().or(Some(gh_user.login.clone()));
    let user = UserRepo::upsert_oauth_user(&state.pool, "github", &subject, email.as_deref(), display_name.as_deref(), gh_user.avatar_url.as_deref()).await?;
    let auth_user: AuthenticatedUser = user.into();
    let jwt = generate_local_jwt(&auth_user, cfg)?;

    let cookie = build_cookie(&cfg.session_cookie_name, &jwt, cfg.session_ttl_secs, cfg.session_cookie_secure, "/");
    let mut resp = Redirect::temporary(&cfg.auth_success_redirect).into_response();
    resp.headers_mut().append(header::SET_COOKIE, cookie.parse().unwrap());
    Ok(resp)
}

async fn fetch_primary_email(client: &reqwest::Client, access_token: &str) -> Result<Option<String>, AppError> {
    let res = client.get(GITHUB_EMAILS_URL)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("User-Agent", "pharmacy-rust-tx")
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(|e| AppError::bad_gateway("Failed to fetch GitHub emails.").with_details(e.to_string()))?;
    if !res.status().is_success() { return Ok(None); }
    let emails: Vec<GitHubEmail> = res.json().await.unwrap_or_default();
    if let Some(e) = emails.iter().find(|e| e.primary && e.verified) { return Ok(Some(e.email.clone())); }
    if let Some(e) = emails.iter().find(|e| e.verified) { return Ok(Some(e.email.clone())); }
    Ok(emails.first().map(|e| e.email.clone()))
}
