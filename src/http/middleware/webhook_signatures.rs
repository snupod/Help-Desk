use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use hmac::{Hmac, Mac};
use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use sha2::Sha256;

use crate::config::services::{Discord, WhatsApp};

type HmacSha256 = Hmac<Sha256>;

#[middleware]
pub async fn verify_whatsapp_signature(
    config: Section<WhatsApp>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    request.load_input().await?;

    let Some(secret) = config.app_secret.as_deref() else {
        laravel::abort!(503, "WhatsApp belum dikonfigurasi.");
    };

    let signature = request.header("x-hub-signature-256").unwrap_or_default();
    let Some(provided) = signature
        .strip_prefix("sha256=")
        .and_then(|value| hex::decode(value).ok())
    else {
        laravel::abort!(401, "Tanda tangan webhook tidak valid.");
    };

    let payload = crate::support::raw_body(&request);

    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        laravel::abort!(500, "App secret WhatsApp tidak valid.");
    };
    mac.update(payload.as_bytes());

    if mac.verify_slice(&provided).is_err() {
        laravel::abort!(401, "Tanda tangan webhook tidak valid.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn verify_discord_signature(
    config: Section<Discord>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    request.load_input().await?;

    let Some(public_key) = config.public_key.as_deref() else {
        laravel::abort!(503, "Discord belum dikonfigurasi.");
    };

    let timestamp = request.header("x-signature-timestamp").unwrap_or_default();
    let signature = request.header("x-signature-ed25519").unwrap_or_default();
    let payload = crate::support::raw_body(&request);

    if !is_valid_discord_signature(public_key, timestamp, signature, &payload) {
        laravel::abort!(401, "Tanda tangan interaksi Discord tidak valid.");
    }

    Ok(next.run(request).await)
}

fn is_valid_discord_signature(public_key: &str, timestamp: &str, signature: &str, payload: &str) -> bool {
    let Ok(key_bytes) = hex::decode(public_key) else {
        return false;
    };
    let Ok(key_bytes) = <[u8; 32]>::try_from(key_bytes) else {
        return false;
    };
    let Ok(key) = VerifyingKey::from_bytes(&key_bytes) else {
        return false;
    };

    let Ok(signature_bytes) = hex::decode(signature) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&signature_bytes) else {
        return false;
    };

    let mut message = Vec::with_capacity(timestamp.len() + payload.len());
    message.extend_from_slice(timestamp.as_bytes());
    message.extend_from_slice(payload.as_bytes());

    key.verify(&message, &signature).is_ok()
}
