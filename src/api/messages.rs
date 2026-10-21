use actix_web::{web, HttpResponse, Responder};
use sqlx::{SqlitePool, Row};
use uuid::Uuid;
use chrono::Utc;
use serde::{Serialize, Deserialize};

use crate::error::{AppError, Result};
use crate::crypto::{HybridCrypto, utils};
use crate::manifest::{Manifest, ManifestBuilder};

#[derive(Debug, Deserialize)]
struct SendMessageRequest {
    sender_email: Option<String>, // Will come from frontend (user's email)
    recipient_email: String,
    message: String,
    time_lock: Option<String>,
}

#[derive(Debug, Serialize)]
struct MessageResponse {
    id: String,
    sender_id: String,
    sender_username: String,
    recipient_id: String,
    recipient_username: String,
    message: String, // Decrypted if you're sender/recipient
    is_time_locked: bool,
    unlock_time: Option<String>,
    created_at: String,
    status: String, // sent, delivered, read
    crypto_mode: String, // PostQuantum, Classical, or Hybrid
    #[serde(skip_serializing_if = "Option::is_none")]
    manifest: Option<Manifest>,
}

async fn send_message(
    pool: web::Data<SqlitePool>,
    req: web::Json<SendMessageRequest>,
) -> Result<impl Responder> {
    // Get sender email from request (in production, extract from JWT)
    let sender_email = req.sender_email.as_ref()
        .ok_or_else(|| AppError::coded(
            actix_web::http::StatusCode::BAD_REQUEST,
            "MISSING_FIELD",
            "sender_email is required",
        ).with_details(serde_json::json!({ "field": "sender_email" })))?;
    
    // Get sender ID
    let sender_row = sqlx::query("SELECT id, username FROM users WHERE email = ?")
        .bind(sender_email)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| AppError::coded(
            actix_web::http::StatusCode::NOT_FOUND,
            "SENDER_NOT_FOUND",
            "Sender not found",
        ))?;
    
    let sender_id: String = sender_row.get(0);
    let sender_username: String = sender_row.get(1);
    
    // Get recipient ID
    let recipient_row = sqlx::query("SELECT id, username FROM users WHERE email = ?")
        .bind(&req.recipient_email)
        .fetch_optional(pool.get_ref())
        .await?
        .ok_or_else(|| AppError::coded(
            actix_web::http::StatusCode::NOT_FOUND,
            "RECIPIENT_NOT_FOUND",
            "Recipient not found",
        ))?;
    
    let recipient_id: String = recipient_row.get(0);
    let recipient_username: String = recipient_row.get(1);
     
    // Get current crypto mode from system config
    let mode_row = sqlx::query("SELECT config_value FROM system_config WHERE config_key = 'crypto_mode' LIMIT 1")
        .fetch_optional(pool.get_ref())
        .await?;
    
    let crypto_mode = mode_row
        .and_then(|row| row.get::<Option<String>, _>(0))
        .unwrap_or_else(|| "Hybrid".to_string());
    
    let mut manifest = ManifestBuilder::new(&crypto_mode)
        .settings(serde_json::json!({ "time_locked": req.time_lock.is_some() }));
    manifest.warn("A plaintext copy is kept server-side so the sender can read their own sent messages.");

    // Initialize hybrid crypto
    let hybrid = HybridCrypto::new()?;
    
    // Get recipient's public keys from database
    let keys_row = sqlx::query(
        "SELECT pqc_kem_public, classical_kem_public, pqc_sig_public, classical_sig_public 
         FROM keypairs WHERE user_id = ? AND is_active = 1 
         ORDER BY created_at DESC LIMIT 1"
    )
    .bind(&recipient_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::Crypto("Recipient keys not found".to_string()))?;
    
    let recipient_public_key = crate::crypto::hybrid::HybridPublicKey {
        pqc_kem: keys_row.get(0),
        classical_kem: keys_row.get(1),
        pqc_sig: keys_row.get(2),
        classical_sig: keys_row.get(3),
    };
    
    // Encrypt message with hybrid KEM
    let t = std::time::Instant::now();
    let encapsulation = hybrid.encapsulate(&recipient_public_key)?;
    manifest.timing("hybrid_encapsulate", t.elapsed().as_secs_f64() * 1000.0);
    
    // Encrypt actual message with AES using the shared secret
    let t = std::time::Instant::now();
    let (ciphertext, nonce) = utils::encrypt_aes_gcm(
        req.message.as_bytes(),
        &encapsulation.combined_secret
    )?;
    manifest.timing("aes_gcm_encrypt", t.elapsed().as_secs_f64() * 1000.0);
    manifest.bytes(req.message.len() as u64, ciphertext.len() as u64);
    
    // Get sender's signing keys
    let sender_keys_row = sqlx::query(
        "SELECT pqc_sig_secret, classical_sig_secret 
         FROM keypairs WHERE user_id = ? AND is_active = 1 
         ORDER BY created_at DESC LIMIT 1"
    )
    .bind(&sender_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::Crypto("Sender keys not found".to_string()))?;
    
    let sender_secret_key = crate::crypto::hybrid::HybridSecretKey {
        pqc_kem: vec![], // Not needed for signing
        classical_kem: vec![],
        pqc_sig: sender_keys_row.get(0),
        classical_sig: sender_keys_row.get(1),
    };
    
    // Sign the ciphertext with hybrid signatures
    let t = std::time::Instant::now();
    let (pqc_sig, classical_sig) = hybrid.hybrid_sign(&ciphertext, &sender_secret_key)?;
    manifest.timing("hybrid_sign", t.elapsed().as_secs_f64() * 1000.0);
    
    // Create message record
    let message_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let manifest = manifest.build();

    sqlx::query(
        "INSERT INTO messages (id, sender_id, recipient_id, plaintext, ciphertext, nonce, shared_secret,
         pqc_signature, classical_signature, pqc_ciphertext, classical_ephemeral_public,
         is_time_locked, unlock_time, created_at, crypto_mode, manifest)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&message_id)
    .bind(&sender_id)
    .bind(&recipient_id)
    .bind(&req.message) // Store plaintext for sender to view
    .bind(&ciphertext)
    .bind(&nonce)
    .bind(&encapsulation.combined_secret) // Store shared secret for recipient to decrypt
    .bind(&pqc_sig)
    .bind(&classical_sig)
    .bind(&encapsulation.pqc_ciphertext)
    .bind(&encapsulation.classical_ephemeral_public)
    .bind(req.time_lock.is_some() as i32)
    .bind(&req.time_lock)
    .bind(&now)
    .bind(&crypto_mode) // Store which crypto mode was used
    .bind(serde_json::to_string(&manifest).ok()) // Shown again by the Inspect view
    .execute(pool.get_ref())
    .await?;
    
    Ok(HttpResponse::Created().json(MessageResponse {
        id: message_id,
        sender_id,
        sender_username,
        recipient_id,
        recipient_username,
        message: req.message.clone(),
        is_time_locked: req.time_lock.is_some(),
        unlock_time: req.time_lock.clone(),
        created_at: now,
        status: "sent".to_string(),
        crypto_mode: crypto_mode.clone(),
        manifest: Some(manifest),
    }))
}

async fn get_messages(
    pool: web::Data<SqlitePool>,
    user_id: web::Path<String>,
) -> Result<impl Responder> {
    // Receive path decrypts AES-256-GCM with the stored sender shared secret.
    // It does not run hybrid decapsulation (classical ECDH receive is not an inverse of encapsulate).

    // Get messages for this user (both sent and received)
    let rows = sqlx::query(
        "SELECT m.id, m.sender_id, m.recipient_id, m.plaintext, m.ciphertext, m.nonce, m.shared_secret,
                m.is_time_locked, m.unlock_time, m.created_at, m.read_at,
                s.username as sender_username, s.email as sender_email,
                r.username as recipient_username, r.email as recipient_email,
                COALESCE(m.crypto_mode, 'Hybrid') as crypto_mode
         FROM messages m
         JOIN users s ON m.sender_id = s.id
         JOIN users r ON m.recipient_id = r.id
         WHERE m.sender_id = ? OR m.recipient_id = ?
         ORDER BY m.created_at ASC"
    )
    .bind(&user_id.as_str())
    .bind(&user_id.as_str())
    .fetch_all(pool.get_ref())
    .await?;
    
    let mut messages = Vec::new();
    
    for row in rows {
        let msg_id: String = row.get(0);
        let sender_id: String = row.get(1);
        let recipient_id: String = row.get(2);
        let plaintext_stored: String = row.get(3);
        let ciphertext: Vec<u8> = row.get(4);
        let nonce: Vec<u8> = row.get(5);
        let shared_secret: Vec<u8> = row.get(6);
        let is_time_locked: i32 = row.get(7);
        let unlock_time: Option<String> = row.get(8);
        let created_at: String = row.get(9);
        let read_at: Option<String> = row.get(10);
        let sender_username: String = row.get(11);
        let sender_email: String = row.get(12);
        let recipient_username: String = row.get(13);
        let recipient_email: String = row.get(14);
        let crypto_mode: String = row.get(15);
        
        // Determine status
        let status = if read_at.is_some() {
            "read"
        } else if recipient_id == *user_id {
            "delivered"
        } else {
            "sent"
        };
        
        // Get message based on user role
        let message = if sender_id == *user_id {
            // User is the sender - use stored plaintext
            plaintext_stored
        } else if recipient_id == *user_id {
            // User is the recipient - decrypt using stored shared secret
            if shared_secret.is_empty() {
                "[No Shared Secret]".to_string()
            } else {
                // Decrypt the message using AES-256-GCM with stored shared secret
                match utils::decrypt_aes_gcm(&ciphertext, &shared_secret, &nonce) {
                    Ok(plaintext) => {
                        String::from_utf8(plaintext)
                            .unwrap_or_else(|_| "[Decryption Error: Invalid UTF-8]".to_string())
                    }
                    Err(_) => "[Decryption Failed]".to_string(),
                }
            }
        } else {
            // User is neither sender nor recipient
            "[Encrypted]".to_string()
        };
        
        messages.push(MessageResponse {
            id: msg_id,
            sender_id,
            sender_username,
            recipient_id,
            recipient_username,
            message,
            is_time_locked: is_time_locked != 0,
            unlock_time,
            created_at,
            status: status.to_string(),
            crypto_mode,
            manifest: None,
        });
    }
    
    Ok(HttpResponse::Ok().json(messages))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/messages")
            .route("", web::post().to(send_message))
            .route("/{user_id}", web::get().to(get_messages))
            .route("/{id}/trace", web::get().to(super::inspect::trace))
            .route("/{id}/tamper", web::post().to(super::inspect::tamper))
    );
}
