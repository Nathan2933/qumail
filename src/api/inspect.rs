//! "Under the hood" views of a stored message, for demos.
//!
//! `GET  /api/v1/messages/{id}/trace`  walks the send pipeline step by step
//! with real sizes, byte previews and timings, and re-checks the signatures
//! and decryption live.
//!
//! `POST /api/v1/messages/{id}/tamper` flips one bit in a copy of the stored
//! ciphertext or a signature and runs the same checks on it. The stored
//! message is never changed, so the demo can be repeated.

use std::time::Instant;

use actix_web::http::StatusCode;
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{Row, SqlitePool};

use crate::crypto::hybrid::HybridPublicKey;
use crate::crypto::{utils, HybridCrypto};
use crate::error::{AppError, Result};

struct Stored {
    id: String,
    created_at: String,
    crypto_mode: String,
    sender: (String, String),
    recipient: (String, String),
    plaintext_len: usize,
    ciphertext: Vec<u8>,
    nonce: Vec<u8>,
    shared_secret: Vec<u8>,
    pqc_signature: Vec<u8>,
    classical_signature: Vec<u8>,
    pqc_ciphertext: Vec<u8>,
    ephemeral_public: Vec<u8>,
    manifest: Option<Value>,
    recipient_kem_public: Vec<u8>,
    recipient_ecdh_public: Vec<u8>,
    sender_keys: HybridPublicKey,
}

async fn load(pool: &SqlitePool, id: &str) -> Result<Stored> {
    let row = sqlx::query(
        "SELECT m.id, m.created_at, COALESCE(m.crypto_mode, 'Hybrid'), m.sender_id, s.username,
                m.recipient_id, r.username, m.plaintext, m.ciphertext, m.nonce, m.shared_secret,
                m.pqc_signature, m.classical_signature, m.pqc_ciphertext,
                COALESCE(m.classical_ephemeral_public, x''), m.manifest
         FROM messages m
         JOIN users s ON s.id = m.sender_id
         JOIN users r ON r.id = m.recipient_id
         WHERE m.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| {
        AppError::coded(StatusCode::NOT_FOUND, "MESSAGE_NOT_FOUND", format!("No message with id {}", id))
            .with_details(json!({ "message_id": id }))
    })?;

    let keys = |user_id: String| async move {
        sqlx::query(
            "SELECT pqc_kem_public, classical_kem_public, pqc_sig_public, classical_sig_public
             FROM keypairs WHERE user_id = ? AND is_active = 1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
    };
    let sender_id: String = row.get(3);
    let recipient_id: String = row.get(5);
    let missing = || AppError::coded(StatusCode::CONFLICT, "KEYS_NOT_FOUND", "A participant has no active key pair");
    let sk = keys(sender_id.clone()).await?.ok_or_else(missing)?;
    let rk = keys(recipient_id.clone()).await?.ok_or_else(missing)?;

    Ok(Stored {
        id: row.get(0),
        created_at: row.get(1),
        crypto_mode: row.get(2),
        sender: (sender_id, row.get(4)),
        recipient: (recipient_id, row.get(6)),
        plaintext_len: row.get::<String, _>(7).len(),
        ciphertext: row.get(8),
        nonce: row.get(9),
        shared_secret: row.get(10),
        pqc_signature: row.get(11),
        classical_signature: row.get(12),
        pqc_ciphertext: row.get(13),
        ephemeral_public: row.get(14),
        manifest: row.get::<Option<String>, _>(15).and_then(|m| serde_json::from_str(&m).ok()),
        recipient_kem_public: rk.get(0),
        recipient_ecdh_public: rk.get(1),
        sender_keys: HybridPublicKey { pqc_kem: vec![], classical_kem: vec![], pqc_sig: sk.get(2), classical_sig: sk.get(3) },
    })
}

/// First bytes as hex, so the UI can show real data without dumping kilobytes.
fn preview(bytes: &[u8]) -> String {
    let shown = hex::encode(&bytes[..bytes.len().min(16)]);
    if bytes.len() > 16 { format!("{}…", shown) } else { shown }
}

fn fingerprint(bytes: &[u8]) -> String {
    hex::encode(&Sha256::digest(bytes)[..8])
}

struct Checks {
    decrypt_ok: bool,
    decrypt_error: Option<String>,
    decrypt_ms: f64,
    mldsa_ok: bool,
    ecdsa_ok: bool,
    verify_ms: f64,
    protection_level: String,
}

/// Runs the receive-side checks on (possibly tampered) bytes.
fn run_checks(s: &Stored, ciphertext: &[u8], pqc_sig: &[u8], classical_sig: &[u8]) -> Result<Checks> {
    let hybrid = HybridCrypto::new()?;
    let t = Instant::now();
    let decrypted = utils::decrypt_aes_gcm(ciphertext, &s.shared_secret, &s.nonce);
    let decrypt_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let status = hybrid.hybrid_verify(ciphertext, pqc_sig, classical_sig, &s.sender_keys)?;
    let verify_ms = t.elapsed().as_secs_f64() * 1000.0;
    Ok(Checks {
        decrypt_ok: decrypted.is_ok(),
        decrypt_error: decrypted.err().map(|_| "AES-GCM authentication tag mismatch: the ciphertext was changed".to_string()),
        decrypt_ms,
        mldsa_ok: status.mldsa_healthy,
        ecdsa_ok: status.ecdsa_healthy,
        verify_ms,
        protection_level: status.protection_level,
    })
}

fn checks_json(c: &Checks) -> Value {
    json!({
        "decrypt_ok": c.decrypt_ok,
        "decrypt_error": c.decrypt_error,
        "ml_dsa_ok": c.mldsa_ok,
        "ecdsa_ok": c.ecdsa_ok,
        "protection_level": c.protection_level,
    })
}

fn timing(manifest: &Option<Value>, name: &str) -> Value {
    manifest.as_ref().and_then(|m| m["timings_ms"].get(name).cloned()).unwrap_or(Value::Null)
}

fn ok_status(ok: bool) -> &'static str {
    if ok { "ok" } else { "failed" }
}

pub async fn trace(pool: web::Data<SqlitePool>, id: web::Path<String>) -> Result<HttpResponse> {
    let s = load(&pool, &id).await?;
    let s = web::block(move || -> Result<(Stored, Checks)> {
        let c = run_checks(&s, &s.ciphertext, &s.pqc_signature, &s.classical_signature)?;
        Ok((s, c))
    })
    .await
    .map_err(|_| AppError::Internal)?;
    let (s, c) = s?;
    let m = &s.manifest;

    let steps = json!([
        {
            "key": "plaintext", "title": "Plaintext", "status": "info", "ms": null,
            "summary": "What the sender typed. It never leaves the server unencrypted for the recipient.",
            "items": [{ "label": "Size", "value": format!("{} bytes", s.plaintext_len) }]
        },
        {
            "key": "ml_kem", "title": "ML-KEM-768 encapsulation (post-quantum)", "status": "ok",
            "ms": timing(m, "hybrid_encapsulate"),
            "summary": "A fresh shared secret is wrapped for the recipient's lattice public key.",
            "items": [
                { "label": "Recipient public key", "value": format!("{} bytes · fp {}", s.recipient_kem_public.len(), fingerprint(&s.recipient_kem_public)) },
                { "label": "Kyber ciphertext", "value": format!("{} bytes", s.pqc_ciphertext.len()) },
                { "label": "Bytes", "value": preview(&s.pqc_ciphertext), "mono": true }
            ]
        },
        {
            "key": "ecdh", "title": "ECDH P-384 key agreement (classical)", "status": "ok", "ms": null,
            "summary": "A second secret from classical elliptic curves, so the message stays safe if either layer is broken.",
            "items": [
                { "label": "Recipient public key", "value": format!("{} bytes · fp {}", s.recipient_ecdh_public.len(), fingerprint(&s.recipient_ecdh_public)) },
                { "label": "Ephemeral public key", "value": format!("{} bytes", s.ephemeral_public.len()) },
                { "label": "Bytes", "value": preview(&s.ephemeral_public), "mono": true }
            ]
        },
        {
            "key": "combine", "title": "Combine secrets → AES-256 key", "status": "ok", "ms": null,
            "summary": "SHA-384 over both secrets (qumail-hybrid-v1), cut to a 256-bit key.",
            "items": [
                { "label": "Key size", "value": format!("{} bytes", s.shared_secret.len()) },
                { "label": "Key fingerprint", "value": fingerprint(&s.shared_secret), "mono": true }
            ]
        },
        {
            "key": "aes", "title": "AES-256-GCM encryption", "status": "ok", "ms": timing(m, "aes_gcm_encrypt"),
            "summary": "The message is encrypted and gets a 16-byte authentication tag.",
            "items": [
                { "label": "Nonce", "value": hex::encode(&s.nonce), "mono": true },
                { "label": "Ciphertext", "value": format!("{} bytes (incl. 16-byte tag)", s.ciphertext.len()) },
                { "label": "Bytes", "value": preview(&s.ciphertext), "mono": true }
            ]
        },
        {
            "key": "sign", "title": "Hybrid signature (ML-DSA-65 + ECDSA P-384)", "status": "ok", "ms": timing(m, "hybrid_sign"),
            "summary": "The sender signs the ciphertext with both a lattice and a classical key.",
            "items": [
                { "label": "ML-DSA-65 signature", "value": format!("{} bytes", s.pqc_signature.len()) },
                { "label": "Bytes", "value": preview(&s.pqc_signature), "mono": true },
                { "label": "ECDSA signature", "value": format!("{} bytes", s.classical_signature.len()) }
            ]
        },
        {
            "key": "verify", "title": "Signatures checked now", "status": ok_status(c.mldsa_ok && c.ecdsa_ok),
            "ms": (c.verify_ms * 1000.0).round() / 1000.0,
            "summary": "Verified live against the sender's public keys, not read from a flag.",
            "items": [
                { "label": "ML-DSA-65", "value": if c.mldsa_ok { "valid" } else { "INVALID" }, "ok": c.mldsa_ok },
                { "label": "ECDSA P-384", "value": if c.ecdsa_ok { "valid" } else { "INVALID" }, "ok": c.ecdsa_ok },
                { "label": "Protection", "value": c.protection_level }
            ]
        },
        {
            "key": "decrypt", "title": "Decryption checked now", "status": ok_status(c.decrypt_ok),
            "ms": (c.decrypt_ms * 1000.0).round() / 1000.0,
            "summary": "The ciphertext is opened again and its tag checked.",
            "items": [{ "label": "Result", "value": c.decrypt_error.clone().unwrap_or_else(|| "decrypted, tag valid".into()), "ok": c.decrypt_ok }]
        }
    ]);

    Ok(HttpResponse::Ok().json(json!({
        "message_id": s.id,
        "created_at": s.created_at,
        "crypto_mode": s.crypto_mode,
        "sender": { "id": s.sender.0, "username": s.sender.1 },
        "recipient": { "id": s.recipient.0, "username": s.recipient.1 },
        "steps": steps,
        "checks": checks_json(&c),
        "manifest": s.manifest,
    })))
}

#[derive(Deserialize)]
pub struct TamperRequest {
    /// `ciphertext`, `ml_dsa_signature` or `ecdsa_signature`.
    target: String,
}

pub async fn tamper(
    pool: web::Data<SqlitePool>,
    id: web::Path<String>,
    req: web::Json<TamperRequest>,
) -> Result<HttpResponse> {
    let target = req.into_inner().target;
    if !["ciphertext", "ml_dsa_signature", "ecdsa_signature"].contains(&target.as_str()) {
        return Err(AppError::coded(
            StatusCode::BAD_REQUEST,
            "INVALID_TAMPER_TARGET",
            "target must be ciphertext, ml_dsa_signature or ecdsa_signature",
        )
        .with_details(json!({ "field": "target", "value": target })));
    }
    let s = load(&pool, &id).await?;

    let result = web::block(move || -> Result<Value> {
        let original = run_checks(&s, &s.ciphertext, &s.pqc_signature, &s.classical_signature)?;

        let (mut ct, mut pqc, mut cl) = (s.ciphertext.clone(), s.pqc_signature.clone(), s.classical_signature.clone());
        let bytes = match target.as_str() {
            "ciphertext" => &mut ct,
            "ml_dsa_signature" => &mut pqc,
            _ => &mut cl,
        };
        if bytes.is_empty() {
            return Err(AppError::coded(StatusCode::CONFLICT, "NOTHING_TO_TAMPER", "That field is empty for this message"));
        }
        let index = bytes.len() / 2;
        let before = bytes[index];
        bytes[index] ^= 0x01;
        let after = bytes[index];
        let len = bytes.len();
        let tampered = run_checks(&s, &ct, &pqc, &cl)?;

        let explanation = match target.as_str() {
            "ciphertext" => "Changing one bit of the ciphertext breaks the AES-GCM tag, so decryption is refused, and both signatures (made over the ciphertext) stop verifying.",
            "ml_dsa_signature" => "A forged ML-DSA signature is rejected. ECDSA still verifies, so the hybrid check drops to classical-only and the message is flagged.",
            _ => "A forged ECDSA signature is rejected. ML-DSA still verifies, so the hybrid check drops to quantum-safe-only and the message is flagged.",
        };
        Ok(json!({
            "message_id": s.id,
            "target": target,
            "flipped": { "byte_index": index, "of_bytes": len, "before": format!("{:02x}", before), "after": format!("{:02x}", after) },
            "original": checks_json(&original),
            "tampered": checks_json(&tampered),
            "explanation": explanation,
            "stored_message_changed": false,
        }))
    })
    .await
    .map_err(|_| AppError::Internal)??;

    Ok(HttpResponse::Ok().json(result))
}
