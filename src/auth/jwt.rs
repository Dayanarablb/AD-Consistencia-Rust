use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, TokenData, Validation};
use serde::{Deserialize, Serialize};
use base64::Engine as _;

use crate::config::AppConfig;
use crate::errors::AppError;
use crate::models::{AuthClaims, AuthenticatedUser};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LocalClaims {
    pub sub: String,
    pub iss: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
    pub email: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub role: String,
    pub provider: String,
    pub uid: i64,
}

impl From<LocalClaims> for AuthClaims {
    fn from(c: LocalClaims) -> Self {
        Self { sub: c.sub, iss: c.iss, aud: c.aud, iat: c.iat, exp: c.exp, email: c.email, name: c.name, avatar_url: c.avatar_url, role: c.role, provider: c.provider, uid: c.uid }
    }
}

pub fn generate_local_jwt(user: &AuthenticatedUser, cfg: &AppConfig) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + Duration::seconds(cfg.jwt_expiration_secs);
    let claims = LocalClaims {
        sub: format!("user:{}", user.id),
        iss: cfg.jwt_issuer.clone(),
        aud: cfg.jwt_audience.clone(),
        iat: now.timestamp(),
        exp: exp.timestamp(),
        email: user.email.clone(),
        name: user.name.clone(),
        avatar_url: user.avatar_url.clone(),
        role: user.role.clone(),
        provider: user.provider.clone(),
        uid: user.id,
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()))
        .map_err(|e| AppError::internal("Failed to generate JWT.").with_details(e.to_string()))
}

pub fn validate_local_jwt(token: &str, cfg: &AppConfig) -> Result<LocalClaims, AppError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[cfg.jwt_issuer.as_str()]);
    validation.set_audience(&[cfg.jwt_audience.as_str()]);
    validation.validate_exp = true;
    validation.leeway = 0;
    let data: TokenData<LocalClaims> = decode(token, &DecodingKey::from_secret(cfg.jwt_secret.as_bytes()), &validation)
        .map_err(map_jwt_error)?;
    if data.claims.exp <= Utc::now().timestamp() {
        return Err(AppError::unauthorized("Token has expired.").with_details("exp claim is in the past"));
    }
    Ok(data.claims)
}

pub fn decode_without_verification(token: &str) -> Result<serde_json::Value, AppError> {
    // Demonstrates decoding without cryptographic verification (insecure on its own).
    // We only base64-decode the payload; no signature or claim validation is performed.
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(AppError::unauthorized("Malformed JWT."));
    }
    let payload = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[1])
        .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(parts[1]))
        .map_err(|e| AppError::unauthorized("Malformed JWT payload.").with_details(e.to_string()))?;
    let value: serde_json::Value = serde_json::from_slice(&payload)
        .map_err(|e| AppError::unauthorized("Malformed JWT JSON payload.").with_details(e.to_string()))?;
    Ok(value)
}

pub fn map_jwt_error(err: jsonwebtoken::errors::Error) -> AppError {
    use jsonwebtoken::errors::ErrorKind;
    match err.kind() {
        ErrorKind::ExpiredSignature => AppError::unauthorized("Token has expired.").with_details(err.to_string()),
        ErrorKind::InvalidSignature => AppError::unauthorized("Token signature is invalid.").with_details(err.to_string()),
        ErrorKind::InvalidIssuer => AppError::unauthorized("Token issuer is invalid.").with_details(err.to_string()),
        ErrorKind::InvalidAudience => AppError::unauthorized("Token audience is invalid.").with_details(err.to_string()),
        ErrorKind::ImmatureSignature => AppError::unauthorized("Token is not yet valid.").with_details(err.to_string()),
        _ => AppError::unauthorized("Token is invalid.").with_details(err.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_cfg() -> AppConfig {
        AppConfig {
            database_url: "postgres://x".into(),
            app_base_url: "http://localhost:3000".into(),
            bind_address: "0.0.0.0:3000".into(),
            jwt_secret: "test-secret-at-least-32-characters-long!!".into(),
            jwt_issuer: "pharmacy-rust-tx".into(),
            jwt_audience: "pharmacy-rust-tx-api".into(),
            jwt_expiration_secs: 3600,
            google_client_id: "".into(), google_client_secret: "".into(), google_redirect_uri: "".into(), google_scopes: "".into(),
            github_client_id: "".into(), github_client_secret: "".into(), github_redirect_uri: "".into(), github_scopes: "".into(),
            auth0_domain: "".into(), auth0_client_id: "".into(), auth0_client_secret: "".into(), auth0_audience: "".into(), auth0_redirect_uri: "".into(), auth0_issuer: "".into(),
            oauth_state_secret: "state-secret-at-least-32-characters-long!!".into(),
            session_cookie_name: "pharmacy_session".into(), session_cookie_secure: false, session_ttl_secs: 86400,
            auth_success_redirect: "/".into(), auth_logout_redirect: "/".into(),
        }
    }
    fn test_user() -> AuthenticatedUser {
        AuthenticatedUser { id: 1, email: Some("a@b.com".into()), name: Some("Test".into()), avatar_url: None, role: "user".into(), provider: "local".into(), provider_subject: "a@b.com".into() }
    }

    #[test]
    fn generates_and_validates_jwt() {
        let cfg = test_cfg();
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let claims = validate_local_jwt(&token, &cfg).unwrap();
        assert_eq!(claims.sub, "user:1");
        assert_eq!(claims.iss, "pharmacy-rust-tx");
        assert_eq!(claims.aud, "pharmacy-rust-tx-api");
        assert_eq!(claims.role, "user");
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn rejects_tampered_token() {
        let cfg = test_cfg();
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let mut parts: Vec<&str> = token.split('.').collect();
        parts[1] = "eyJzdWIiOiJ1c2VyOjk5OSIsInJvbGUiOiJhZG1pbiJ9";
        let tampered = parts.join(".");
        let err = validate_local_jwt(&tampered, &cfg).unwrap_err();
        assert_eq!(err.status, axum::http::StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn rejects_expired_token() {
        let mut cfg = test_cfg();
        cfg.jwt_expiration_secs = -60;
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let err = validate_local_jwt(&token, &cfg).unwrap_err();
        assert!(err.message.contains("expired"));
    }

    #[test]
    fn rejects_wrong_issuer() {
        let cfg = test_cfg();
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let mut cfg2 = cfg.clone();
        cfg2.jwt_issuer = "other".into();
        let err = validate_local_jwt(&token, &cfg2).unwrap_err();
        assert_eq!(err.status, axum::http::StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn rejects_wrong_audience() {
        let cfg = test_cfg();
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let mut cfg2 = cfg.clone();
        cfg2.jwt_audience = "other".into();
        let err = validate_local_jwt(&token, &cfg2).unwrap_err();
        assert_eq!(err.status, axum::http::StatusCode::UNAUTHORIZED);
    }

    #[test]
    fn decode_without_verification_reads_payload_but_verification_rejects_tamper() {
        let cfg = test_cfg();
        let token = generate_local_jwt(&test_user(), &cfg).unwrap();
        let decoded = decode_without_verification(&token).unwrap();
        assert_eq!(decoded["sub"], "user:1");
        let mut parts: Vec<&str> = token.split('.').collect();
        parts[1] = "eyJzdWIiOiJ1c2VyOjk5OSIsInJvbGUiOiJhZG1pbiIsImlzcyI6InBoYXJtYWN5LXJ1c3QtdHgiLCJhdWQiOiJwaGFybWFjeS1ydXN0LXR4LWFwaSIsImlhdCI6MSwiZXhwIjo5OTk5OTk5OTk5LCJ1aWQiOjk5OSwicHJvdmlkZXIiOiJsb2NhbCJ9";
        let tampered = parts.join(".");
        let decoded_tampered = decode_without_verification(&tampered).unwrap();
        assert_eq!(decoded_tampered["role"], "admin");
        assert!(validate_local_jwt(&tampered, &cfg).is_err());
    }
}
