use std::{collections::HashMap, sync::Arc, time::{Duration, Instant}};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use tokio::sync::RwLock;
use crate::{config::AppConfig, errors::AppError};

#[derive(Debug, Deserialize, Clone)]
pub struct Jwk {
    pub kid: Option<String>,
    pub kty: String,
    pub alg: Option<String>,
    pub n: Option<String>,
    pub e: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Jwks {
    pub keys: Vec<Jwk>,
}

#[derive(Clone, Default)]
pub struct JwksCache {
    inner: Arc<RwLock<Option<(Jwks, Instant)>>>,
}

impl JwksCache {
    pub fn new() -> Self { Self { inner: Arc::new(RwLock::new(None)) } }

    pub async fn get(&self, jwks_url: &str) -> Result<Jwks, AppError> {
        {
            let guard = self.inner.read().await;
            if let Some((jwks, fetched_at)) = guard.as_ref() {
                if fetched_at.elapsed() < Duration::from_secs(600) {
                    return Ok(jwks.clone());
                }
            }
        }
        let jwks = fetch_jwks(jwks_url).await?;
        let mut guard = self.inner.write().await;
        *guard = Some((jwks.clone(), Instant::now()));
        Ok(jwks)
    }
}

async fn fetch_jwks(url: &str) -> Result<Jwks, AppError> {
    let res = reqwest::get(url).await
        .map_err(|e| AppError::service_unavailable("Failed to fetch Auth0 JWKS.").with_details(e.to_string()))?;
    let jwks = res.json::<Jwks>().await
        .map_err(|e| AppError::bad_gateway("Invalid JWKS response from Auth0.").with_details(e.to_string()))?;
    Ok(jwks)
}

pub async fn validate_auth0_jwt(token: &str, cfg: &AppConfig, cache: &JwksCache) -> Result<serde_json::Value, AppError> {
    let header = decode_header(token).map_err(|e| AppError::unauthorized("Malformed JWT header.").with_details(e.to_string()))?;
    let kid = header.kid.ok_or_else(|| AppError::unauthorized("JWT header missing kid."))?;
    if header.alg != Algorithm::RS256 {
        return Err(AppError::unauthorized("Unexpected JWT algorithm; RS256 required for Auth0 tokens."));
    }
    let jwks = cache.get(&cfg.auth0_jwks_url()).await?;
    let jwk = jwks.keys.iter().find(|k| k.kid.as_deref() == Some(&kid) && k.kty == "RSA")
        .ok_or_else(|| AppError::unauthorized("No matching JWKS key found for token kid."))?;
    let n = jwk.n.as_ref().ok_or_else(|| AppError::unauthorized("JWK missing modulus."))?;
    let e = jwk.e.as_ref().ok_or_else(|| AppError::unauthorized("JWK missing exponent."))?;
    let decoding_key = DecodingKey::from_rsa_components(n, e)
        .map_err(|e| AppError::unauthorized("Invalid RSA key components.").with_details(e.to_string()))?;

    let mut validation = Validation::new(Algorithm::RS256);
    let issuer = cfg.auth0_issuer();
    validation.set_issuer(&[issuer.as_str()]);
    validation.set_audience(&[cfg.auth0_audience.as_str()]);
    validation.validate_exp = true;

    let data = decode::<serde_json::Value>(token, &decoding_key, &validation)
        .map_err(|e| crate::auth::jwt::map_jwt_error(e))?;
    Ok(data.claims)
}

