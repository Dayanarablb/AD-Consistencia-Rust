use hmac::{Hmac, Mac};
use sha2::Sha256;
use rand::{distributions::Alphanumeric, Rng};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};

type HmacSha256 = Hmac<Sha256>;

pub fn random_token(len: usize) -> String {
    rand::thread_rng().sample_iter(&Alphanumeric).take(len).map(char::from).collect()
}

pub fn sign_state(secret: &str, payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC key");
    mac.update(payload.as_bytes());
    let sig = mac.finalize().into_bytes();
    format!("{}.{}", URL_SAFE_NO_PAD.encode(payload.as_bytes()), URL_SAFE_NO_PAD.encode(sig))
}

pub fn verify_signed_state(secret: &str, signed: &str) -> Option<String> {
    let (p_b64, s_b64) = signed.split_once('.')?;
    let payload = URL_SAFE_NO_PAD.decode(p_b64).ok()?;
    let sig = URL_SAFE_NO_PAD.decode(s_b64).ok()?;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(&payload);
    mac.verify_slice(&sig).ok()?;
    String::from_utf8(payload).ok()
}

pub fn build_cookie(name: &str, value: &str, max_age_secs: i64, secure: bool, path: &str) -> String {
    let secure_attr = if secure { "; Secure" } else { "" };
    // HttpOnly, SameSite=Lax for OAuth flows
    format!("{name}={value}; Path={path}; HttpOnly; SameSite=Lax; Max-Age={max_age_secs}{secure_attr}")
}

pub fn clear_cookie(name: &str, secure: bool, path: &str) -> String {
    let secure_attr = if secure { "; Secure" } else { "" };
    format!("{name}=; Path={path}; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}")
}
