use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AppUser {
    pub id: i64,
    pub email: Option<String>,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub role: String,
    pub provider: String,
    pub provider_subject: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthenticatedUser {
    pub id: i64,
    pub email: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub role: String,
    pub provider: String,
    pub provider_subject: String,
}

impl From<AppUser> for AuthenticatedUser {
    fn from(u: AppUser) -> Self {
        Self { id: u.id, email: u.email, name: u.name, avatar_url: u.avatar_url, role: u.role, provider: u.provider, provider_subject: u.provider_subject }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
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

#[derive(Debug, Serialize)]
pub struct AuthTokenResponse {
    pub token_type: String,
    pub access_token: String,
    pub expires_in: i64,
    pub user: AuthenticatedUser,
}

#[derive(Debug, Deserialize)]
pub struct LocalLoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LocalRegisterRequest {
    pub email: String,
    pub password: String,
    pub name: Option<String>,
}
