use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub app_base_url: String,
    pub bind_address: String,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub jwt_expiration_secs: i64,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_uri: String,
    pub google_scopes: String,
    pub github_client_id: String,
    pub github_client_secret: String,
    pub github_redirect_uri: String,
    pub github_scopes: String,
    pub auth0_domain: String,
    pub auth0_client_id: String,
    pub auth0_client_secret: String,
    pub auth0_audience: String,
    pub auth0_redirect_uri: String,
    pub auth0_issuer: String,
    pub oauth_state_secret: String,
    pub session_cookie_name: String,
    pub session_cookie_secure: bool,
    pub session_ttl_secs: i64,
    pub auth_success_redirect: String,
    pub auth_logout_redirect: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let cfg = Self {
            database_url: req("DATABASE_URL")?,
            app_base_url: env_or("APP_BASE_URL", "http://localhost:3000"),
            bind_address: env_or("APP_BIND_ADDRESS", "0.0.0.0:3000"),
            jwt_secret: req("JWT_SECRET")?,
            jwt_issuer: env_or("JWT_ISSUER", "pharmacy-rust-tx"),
            jwt_audience: env_or("JWT_AUDIENCE", "pharmacy-rust-tx-api"),
            jwt_expiration_secs: env_parse("JWT_EXPIRATION_SECS", 3600)?,
            google_client_id: env_or("GOOGLE_CLIENT_ID", ""),
            google_client_secret: env_or("GOOGLE_CLIENT_SECRET", ""),
            google_redirect_uri: env_or("GOOGLE_REDIRECT_URI", "http://localhost:3000/auth/google/callback"),
            google_scopes: env_or("GOOGLE_SCOPES", "openid email profile"),
            github_client_id: env_or("GITHUB_CLIENT_ID", ""),
            github_client_secret: env_or("GITHUB_CLIENT_SECRET", ""),
            github_redirect_uri: env_or("GITHUB_REDIRECT_URI", "http://localhost:3000/auth/github/callback"),
            github_scopes: env_or("GITHUB_SCOPES", "read:user user:email"),
            auth0_domain: env_or("AUTH0_DOMAIN", ""),
            auth0_client_id: env_or("AUTH0_CLIENT_ID", ""),
            auth0_client_secret: env_or("AUTH0_CLIENT_SECRET", ""),
            auth0_audience: env_or("AUTH0_AUDIENCE", ""),
            auth0_redirect_uri: env_or("AUTH0_REDIRECT_URI", "http://localhost:3000/auth/auth0/callback"),
            auth0_issuer: env_or("AUTH0_ISSUER", ""),
            oauth_state_secret: req("OAUTH_STATE_SECRET")?,
            session_cookie_name: env_or("SESSION_COOKIE_NAME", "pharmacy_session"),
            session_cookie_secure: env_or("SESSION_COOKIE_SECURE", "false") == "true",
            session_ttl_secs: env_parse("SESSION_TTL_SECS", 86400)?,
            auth_success_redirect: env_or("AUTH_SUCCESS_REDIRECT", "http://localhost:3000/"),
            auth_logout_redirect: env_or("AUTH_LOGOUT_REDIRECT", "http://localhost:3000/"),
        };

        if cfg.jwt_secret.len() < 32 || cfg.jwt_secret.contains("CHANGE_ME") {
            return Err("JWT_SECRET must be set to a random value of at least 32 characters".into());
        }
        if cfg.oauth_state_secret.len() < 32 || cfg.oauth_state_secret.contains("CHANGE_ME") {
            return Err("OAUTH_STATE_SECRET must be set to a random value of at least 32 characters".into());
        }
        Ok(cfg)
    }

    pub fn google_configured(&self) -> bool {
        !self.google_client_id.is_empty() && !self.google_client_secret.is_empty()
    }
    pub fn github_configured(&self) -> bool {
        !self.github_client_id.is_empty() && !self.github_client_secret.is_empty()
    }
    pub fn auth0_configured(&self) -> bool {
        !self.auth0_domain.is_empty() && !self.auth0_audience.is_empty()
    }
    pub fn auth0_issuer(&self) -> String {
        if !self.auth0_issuer.is_empty() {
            let v = self.auth0_issuer.trim_end_matches('/').to_string();
            return format!("{}/", v);
        }
        format!("https://{}/", self.auth0_domain.trim_end_matches('/'))
    }
    pub fn auth0_jwks_url(&self) -> String {
        format!("https://{}/.well-known/jwks.json", self.auth0_domain.trim_end_matches('/'))
    }
    pub fn auth0_authorize_url(&self) -> String {
        format!("https://{}/authorize", self.auth0_domain.trim_end_matches('/'))
    }
    pub fn auth0_token_url(&self) -> String {
        format!("https://{}/oauth/token", self.auth0_domain.trim_end_matches('/'))
    }
    pub fn auth0_userinfo_url(&self) -> String {
        format!("https://{}/userinfo", self.auth0_domain.trim_end_matches('/'))
    }
}

fn req(key: &str) -> Result<String, String> {
    env::var(key).map_err(|_| format!("Missing required environment variable: {key}"))
}
fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
fn env_parse<T: std::str::FromStr>(key: &str, default: T) -> Result<T, String> {
    match env::var(key) {
        Ok(v) => v.parse().map_err(|_| format!("Invalid value for {key}")),
        Err(_) => Ok(default),
    }
}
