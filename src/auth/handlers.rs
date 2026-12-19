use axum::{extract::{Query, State}, http::{header, StatusCode}, response::{IntoResponse, Response}, Extension, Json};
use serde::Deserialize;
use serde_json::json;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use rand::rngs::OsRng;

use crate::{auth::{jwt::{generate_local_jwt, decode_without_verification, validate_local_jwt}, oauth::{random_token, sign_state, verify_signed_state, build_cookie, clear_cookie}}, config::AppConfig, errors::{ApiResult, AppError}, models::{AuthenticatedUser, AuthTokenResponse, LocalLoginRequest, LocalRegisterRequest}, repositories::user_repo::UserRepo, state::AppState};

pub async fn register_local(State(state): State<AppState>, Json(body): Json<LocalRegisterRequest>) -> ApiResult<(StatusCode, Json<AuthTokenResponse>)> {
    if body.email.trim().is_empty() || body.password.len() < 8 {
        return Err(AppError::validation("Email is required and password must be at least 8 characters."));
    }
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(body.password.as_bytes(), &salt)
        .map_err(|e| AppError::internal("Failed to hash password.").with_details(e.to_string()))?
        .to_string();
    let user = UserRepo::create_local_user(&state.pool, body.email.trim().to_lowercase().as_str(), &hash, body.name.as_deref()).await?;
    let auth_user: AuthenticatedUser = user.into();
    let token = generate_local_jwt(&auth_user, &state.config)?;
    Ok((StatusCode::CREATED, Json(AuthTokenResponse { token_type: "Bearer".into(), access_token: token, expires_in: state.config.jwt_expiration_secs, user: auth_user })))
}

pub async fn login_local(State(state): State<AppState>, Json(body): Json<LocalLoginRequest>) -> ApiResult<Response> {
    let (user, password_hash) = UserRepo::find_local_by_email(&state.pool, body.email.trim().to_lowercase().as_str()).await?
        .ok_or_else(|| AppError::unauthorized("Invalid email or password."))?;
    let parsed = PasswordHash::new(&password_hash).map_err(|_| AppError::unauthorized("Invalid email or password."))?;
    Argon2::default().verify_password(body.password.as_bytes(), &parsed)
        .map_err(|_| AppError::unauthorized("Invalid email or password."))?;
    let auth_user: AuthenticatedUser = user.into();
    let token = generate_local_jwt(&auth_user, &state.config)?;
    let cookie = build_cookie(&state.config.session_cookie_name, &token, state.config.session_ttl_secs, state.config.session_cookie_secure, "/");
    let mut response = Json(AuthTokenResponse { token_type: "Bearer".into(), access_token: token, expires_in: state.config.jwt_expiration_secs, user: auth_user }).into_response();
    response.headers_mut().append(header::SET_COOKIE, cookie.parse().unwrap());
    Ok(response)
}

pub async fn me(Extension(user): Extension<AuthenticatedUser>) -> Json<AuthenticatedUser> {
    Json(user)
}

pub async fn logout(State(state): State<AppState>) -> Response {
    let cfg = &state.config;
    let cookie = clear_cookie(&cfg.session_cookie_name, cfg.session_cookie_secure, "/");
    let mut resp = Json(json!({"message": "Logged out successfully."})).into_response();
    resp.headers_mut().append(header::SET_COOKIE, cookie.parse().unwrap());
    resp
}

// Auth0 OIDC login (Authorization Code)
#[derive(Deserialize)]
pub struct OAuthCallbackQuery { pub code: Option<String>, pub state: Option<String>, pub error: Option<String> }

pub async fn auth0_login(State(state): State<AppState>) -> Result<Response, AppError> {
    let cfg = &state.config;
    if !cfg.auth0_configured() {
        return Err(AppError::service_unavailable("Auth0 is not configured. Set AUTH0_DOMAIN, AUTH0_CLIENT_ID, AUTH0_CLIENT_SECRET, AUTH0_AUDIENCE."));
    }
    let csrf = random_token(32);
    let nonce = random_token(32);
    UserRepo::save_oauth_state(&state.pool, &csrf, Some(&nonce), "auth0").await?;
    let signed = sign_state(&cfg.oauth_state_secret, &csrf);
    let url = format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={}&nonce={}&audience={}",
        cfg.auth0_authorize_url(),
        urlencoding::encode(&cfg.auth0_client_id),
        urlencoding::encode(&cfg.auth0_redirect_uri),
        urlencoding::encode("openid profile email"),
        urlencoding::encode(&signed),
        urlencoding::encode(&nonce),
        urlencoding::encode(&cfg.auth0_audience),
    );
    Ok(axum::response::Redirect::temporary(&url).into_response())
}

#[derive(Deserialize)]
struct Auth0TokenResponse { access_token: String, id_token: Option<String>, #[allow(dead_code)] token_type: Option<String>, #[allow(dead_code)] expires_in: Option<i64> }
#[derive(Deserialize)]
struct Auth0UserInfo { sub: String, email: Option<String>, name: Option<String>, picture: Option<String> }

pub async fn auth0_callback(State(state): State<AppState>, Query(q): Query<OAuthCallbackQuery>) -> Result<Response, AppError> {
    let cfg = &state.config;
    if let Some(err) = q.error { return Err(AppError::unauthorized(format!("Auth0 OAuth error: {err}"))); }
    let code = q.code.ok_or_else(|| AppError::validation("Missing code parameter."))?;
    let signed_state = q.state.ok_or_else(|| AppError::validation("Missing state parameter."))?;
    let csrf = verify_signed_state(&cfg.oauth_state_secret, &signed_state)
        .ok_or_else(|| AppError::unauthorized("Invalid OAuth state signature."))?;
    let _consumed = UserRepo::consume_oauth_state(&state.pool, &csrf, "auth0").await?
        .ok_or_else(|| AppError::unauthorized("OAuth state is invalid or expired."))?;

    let client = reqwest::Client::new();
    let token_res = client.post(cfg.auth0_token_url())
        .form(&[
            ("grant_type", "authorization_code"),
            ("client_id", cfg.auth0_client_id.as_str()),
            ("client_secret", cfg.auth0_client_secret.as_str()),
            ("code", code.as_str()),
            ("redirect_uri", cfg.auth0_redirect_uri.as_str()),
        ])
        .send().await.map_err(|e| AppError::bad_gateway("Failed to exchange Auth0 code.").with_details(e.to_string()))?;
    if !token_res.status().is_success() {
        let body = token_res.text().await.unwrap_or_default();
        return Err(AppError::bad_gateway("Auth0 token exchange failed.").with_details(body));
    }
    let token: Auth0TokenResponse = token_res.json().await.map_err(|e| AppError::bad_gateway("Invalid Auth0 token response.").with_details(e.to_string()))?;

    // Fetch userinfo
    let ui: Auth0UserInfo = client.get(cfg.auth0_userinfo_url())
        .bearer_auth(&token.access_token)
        .send().await.map_err(|e| AppError::bad_gateway("Failed to fetch Auth0 userinfo.").with_details(e.to_string()))?
        .json().await.map_err(|e| AppError::bad_gateway("Invalid Auth0 userinfo.").with_details(e.to_string()))?;

    let user = UserRepo::upsert_oauth_user(&state.pool, "auth0", &ui.sub, ui.email.as_deref(), ui.name.as_deref(), ui.picture.as_deref()).await?;
    let auth_user: AuthenticatedUser = user.into();
    let local_jwt = generate_local_jwt(&auth_user, cfg)?;

    // Return page showing both: local session JWT and (if present) Auth0 access token info for the assignment demo
    let cookie = build_cookie(&cfg.session_cookie_name, &local_jwt, cfg.session_ttl_secs, cfg.session_cookie_secure, "/");
    let body = json!({
        "message": "Auth0 authentication successful. Local session created.",
        "local_session_jwt": { "token_type": "Bearer", "access_token": local_jwt, "expires_in": cfg.jwt_expiration_secs },
        "auth0_access_token_present": !token.access_token.is_empty(),
        "auth0_id_token_present": token.id_token.is_some(),
        "user": auth_user,
        "note": "Use the Auth0 access token against protected /api/auth0/* resources when calling the API with an Auth0-issued token."
    });
    let mut resp = Json(body).into_response();
    resp.headers_mut().append(header::SET_COOKIE, cookie.parse().unwrap());
    Ok(resp)
}

// Debug/inspection endpoint (demonstrates decode vs verify) - protected
pub async fn inspect_token(State(state): State<AppState>, Json(body): Json<serde_json::Value>) -> ApiResult<Json<serde_json::Value>> {
    let token = body.get("token").and_then(|v| v.as_str()).ok_or_else(|| AppError::validation("Field 'token' is required."))?;
    let decoded_unverified = decode_without_verification(token).ok();
    let verified = validate_local_jwt(token, &state.config);
    match verified {
        Ok(claims) => Ok(Json(json!({
            "signature_verified": true,
            "decoded_without_verification": decoded_unverified,
            "verified_claims": claims,
            "note": "Decoding reads the payload but DOES NOT prove authenticity. Signature verification passed here."
        }))),
        Err(e) => Ok(Json(json!({
            "signature_verified": false,
            "decoded_without_verification": decoded_unverified,
            "verification_error": { "status": e.status.as_u16(), "code": e.code, "message": e.message },
            "note": "Payload may be readable without verification, but the token MUST be rejected when signature/claims are invalid."
        }))),
    }
}
