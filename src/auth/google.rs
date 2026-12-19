use axum::{extract::{Query, State}, response::{IntoResponse, Redirect, Response}, http::{header, StatusCode}, Json};
use serde::Deserialize;
use serde_json::json;
use crate::{auth::oauth::{random_token, sign_state, verify_signed_state, build_cookie}, errors::{ApiResult, AppError, RequestId}, repositories::user_repo::UserRepo, state::AppState, models::{AuthenticatedUser, AuthTokenResponse}};
use crate::auth::jwt::generate_local_jwt;

const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";

#[derive(Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub async fn google_login(State(state): State<AppState>) -> Result<Response, AppError> {
    let cfg = &state.config;
    if !cfg.google_configured() {
        return Err(AppError::service_unavailable("Google OAuth is not configured. Set GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET."));
    }
    let csrf = random_token(32);
    let nonce = random_token(32);
    // store state -> nonce in DB (server-side validation)
    UserRepo::save_oauth_state(&state.pool, &csrf, Some(&nonce), "google").await?;
    let signed = sign_state(&cfg.oauth_state_secret, &csrf);
    let scope = urlencoding::encode(&cfg.google_scopes);
    let redirect = urlencoding::encode(&cfg.google_redirect_uri);
    let client_id = urlencoding::encode(&cfg.google_client_id);
    let url = format!(
        "{GOOGLE_AUTH_URL}?response_type=code&client_id={client_id}&redirect_uri={redirect}&scope={scope}&state={}&nonce={}&access_type=offline&prompt=consent",
        urlencoding::encode(&signed), urlencoding::encode(&nonce)
    );
    Ok(Redirect::temporary(&url).into_response())
}

#[derive(Deserialize)]
struct GoogleTokenResponse { access_token: String, id_token: Option<String>, #[allow(dead_code)] expires_in: Option<i64>, token_type: Option<String> }
#[derive(Debug, Deserialize)]
struct GoogleIdClaims {
    sub: String, email: Option<String>, email_verified: Option<bool>,
    name: Option<String>, picture: Option<String>,
    iss: String, aud: String, exp: i64, nonce: Option<String>,
}

pub async fn google_callback(
    State(state): State<AppState>,
    Query(q): Query<OAuthCallbackQuery>,
) -> Result<Response, AppError> {
    let cfg = &state.config;
    if let Some(err) = q.error { return Err(AppError::unauthorized(format!("Google OAuth error: {err}"))); }
    let code = q.code.ok_or_else(|| AppError::validation("Missing code parameter."))?;
    let signed_state = q.state.ok_or_else(|| AppError::validation("Missing state parameter."))?;
    let csrf = verify_signed_state(&cfg.oauth_state_secret, &signed_state)
        .ok_or_else(|| AppError::unauthorized("Invalid OAuth state signature."))?;
    let consumed = UserRepo::consume_oauth_state(&state.pool, &csrf, "google").await?
        .ok_or_else(|| AppError::unauthorized("OAuth state is invalid or expired."))?;
    let nonce = consumed.nonce
        .ok_or_else(|| AppError::unauthorized("OAuth state is missing its nonce."))?;

    // Exchange code
    let client = reqwest::Client::new();
    let token_res = client.post(GOOGLE_TOKEN_URL)
        .form(&[
            ("code", code.as_str()),
            ("client_id", cfg.google_client_id.as_str()),
            ("client_secret", cfg.google_client_secret.as_str()),
            ("redirect_uri", cfg.google_redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send().await.map_err(|e| AppError::bad_gateway("Failed to exchange Google authorization code.").with_details(e.to_string()))?;
    if !token_res.status().is_success() {
        let body = token_res.text().await.unwrap_or_default();
        return Err(AppError::bad_gateway("Google token exchange failed.").with_details(body));
    }
    let token: GoogleTokenResponse = token_res.json().await.map_err(|e| AppError::bad_gateway("Invalid Google token response.").with_details(e.to_string()))?;

    let id_token = token.id_token.ok_or_else(|| AppError::bad_gateway("Google did not return an id_token."))?;
    let claims = verify_google_id_token(&id_token, &cfg.google_client_id, &nonce).await?;

    // Upsert user
    let user = UserRepo::upsert_oauth_user(
        &state.pool, "google", &claims.sub,
        claims.email.as_deref(), claims.name.as_deref(), claims.picture.as_deref(),
    ).await?;
    let auth_user: AuthenticatedUser = user.into();
    let jwt = generate_local_jwt(&auth_user, cfg)?;

    // Set session cookie and redirect
    let cookie = build_cookie(&cfg.session_cookie_name, &jwt, cfg.session_ttl_secs, cfg.session_cookie_secure, "/");
    let mut resp = Redirect::temporary(&cfg.auth_success_redirect).into_response();
    resp.headers_mut().append(header::SET_COOKIE, cookie.parse().unwrap());
    Ok(resp)
}

async fn verify_google_id_token(id_token: &str, client_id: &str, expected_nonce: &str) -> Result<GoogleIdClaims, AppError> {
    // Fetch JWKS
    let jwks: crate::auth::auth0::Jwks = reqwest::get(GOOGLE_JWKS_URL).await
        .map_err(|e| AppError::service_unavailable("Failed to fetch Google JWKS.").with_details(e.to_string()))?
        .json().await.map_err(|e| AppError::bad_gateway("Invalid Google JWKS.").with_details(e.to_string()))?;
    let header = jsonwebtoken::decode_header(id_token).map_err(|e| AppError::unauthorized("Invalid Google ID token header.").with_details(e.to_string()))?;
    let kid = header.kid.ok_or_else(|| AppError::unauthorized("Google ID token missing kid."))?;
    let jwk = jwks.keys.iter().find(|k| k.kid.as_deref() == Some(&kid)).ok_or_else(|| AppError::unauthorized("No matching Google JWKS key."))?;
    let n = jwk.n.as_ref().ok_or_else(|| AppError::unauthorized("JWK missing n."))?;
    let e = jwk.e.as_ref().ok_or_else(|| AppError::unauthorized("JWK missing e."))?;
    let key = jsonwebtoken::DecodingKey::from_rsa_components(n, e).map_err(|e| AppError::unauthorized("Invalid JWK.").with_details(e.to_string()))?;
    let mut validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256);
    validation.set_audience(&[client_id]);
    validation.set_issuer(&["https://accounts.google.com", "accounts.google.com"]);
    validation.validate_exp = true;
    let data = jsonwebtoken::decode::<GoogleIdClaims>(id_token, &key, &validation)
        .map_err(crate::auth::jwt::map_jwt_error)?;
    // nonce check
    if data.claims.nonce.as_deref() != Some(expected_nonce) {
        return Err(AppError::unauthorized("Google ID token nonce mismatch."));
    }
    if data.claims.email_verified == Some(false) {
        return Err(AppError::unauthorized("Google email is not verified."));
    }
    Ok(data.claims)
}
