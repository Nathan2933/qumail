use actix_web::{web, HttpResponse, Responder, HttpRequest};
use sqlx::{SqlitePool, Row};
use serde::{Serialize, Deserialize};
use chrono::Utc;

use crate::error::{AppError, Result};

#[derive(Debug, Deserialize)]
struct SetCryptoModeRequest {
    mode: String,  // "PostQuantum", "Classical", or "Hybrid"
    reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct CryptoModeResponse {
    current_mode: String,
    last_updated: String,
    updated_by: Option<String>,
}

#[derive(Debug, Serialize)]
struct CryptoModeAuditEntry {
    id: i64,
    previous_mode: String,
    new_mode: String,
    changed_by: String,
    changed_at: String,
    reason: Option<String>,
}

/// Get current crypto mode
async fn get_crypto_mode(
    pool: web::Data<SqlitePool>,
) -> Result<impl Responder> {
    let row = sqlx::query(
        "SELECT config_value, updated_at, updated_by FROM system_config 
         WHERE config_key = 'crypto_mode'"
    )
    .fetch_one(pool.get_ref())
    .await?;

    let current_mode: String = row.get(0);
    let updated_at: String = row.get(1);
    let updated_by: Option<String> = row.get(2);

    Ok(HttpResponse::Ok().json(CryptoModeResponse {
        current_mode,
        last_updated: updated_at,
        updated_by,
    }))
}

/// Set crypto mode (admin only)
async fn set_crypto_mode(
    pool: web::Data<SqlitePool>,
    req: web::Json<SetCryptoModeRequest>,
    _http_req: HttpRequest,
) -> Result<impl Responder> {
    // TODO: Extract admin user from JWT token
    let admin_user = "admin".to_string(); // Placeholder

    // Validate mode
    if !["PostQuantum", "Classical", "Hybrid"].contains(&req.mode.as_str()) {
        return Err(AppError::Validation(format!(
            "Invalid crypto mode. Must be PostQuantum, Classical, or Hybrid"
        )));
    }

    // Get current mode
    let current_mode: String = sqlx::query_scalar(
        "SELECT config_value FROM system_config WHERE config_key = 'crypto_mode'"
    )
    .fetch_one(pool.get_ref())
    .await?;

    if current_mode == req.mode {
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "Crypto mode unchanged",
            "current_mode": current_mode
        })));
    }

    // Update mode
    let now = Utc::now().to_rfc3339();
    
    sqlx::query(
        "UPDATE system_config SET config_value = ?, updated_at = ?, updated_by = ? 
         WHERE config_key = 'crypto_mode'"
    )
    .bind(&req.mode)
    .bind(&now)
    .bind(&admin_user)
    .execute(pool.get_ref())
    .await?;

    // Log to audit table
    sqlx::query(
        "INSERT INTO crypto_mode_audit (previous_mode, new_mode, changed_by, changed_at, reason)
         VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&current_mode)
    .bind(&req.mode)
    .bind(&admin_user)
    .bind(&now)
    .bind(&req.reason)
    .execute(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Crypto mode updated successfully",
        "previous_mode": current_mode,
        "new_mode": req.mode,
        "updated_by": admin_user,
        "updated_at": now
    })))
}

/// Get crypto mode change history (admin only)
async fn get_crypto_mode_history(
    pool: web::Data<SqlitePool>,
) -> Result<impl Responder> {
    let rows = sqlx::query(
        "SELECT id, previous_mode, new_mode, changed_by, changed_at, reason 
         FROM crypto_mode_audit 
         ORDER BY changed_at DESC 
         LIMIT 50"
    )
    .fetch_all(pool.get_ref())
    .await?;

    let mut history = Vec::new();
    for row in rows {
        history.push(CryptoModeAuditEntry {
            id: row.get(0),
            previous_mode: row.get(1),
            new_mode: row.get(2),
            changed_by: row.get(3),
            changed_at: row.get(4),
            reason: row.get(5),
        });
    }

    Ok(HttpResponse::Ok().json(history))
}

/// Get system statistics (admin only)
async fn get_system_stats(
    pool: web::Data<SqlitePool>,
) -> Result<impl Responder> {
    // Get user counts
    let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool.get_ref())
        .await
        .unwrap_or(0);

    // Get message counts
    let total_messages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM messages")
        .fetch_one(pool.get_ref())
        .await
        .unwrap_or(0);

    // Get current crypto mode (with fallback)
    let crypto_mode: String = sqlx::query_scalar(
        "SELECT config_value FROM system_config WHERE config_key = 'crypto_mode'"
    )
    .fetch_one(pool.get_ref())
    .await
    .unwrap_or_else(|_| "Hybrid".to_string());

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "users": {
            "total": total_users,
            "admins": 1,
            "regular": total_users
        },
        "messages": {
            "total": total_messages
        },
        "crypto": {
            "current_mode": crypto_mode
        }
    })))
}

/// Everything an admin may want in one download: counts, crypto mode,
/// recent mode changes, job totals and the crypto libraries in use.
async fn get_system_report(
    pool: web::Data<SqlitePool>,
) -> Result<impl Responder> {
    let count = |sql: &'static str| {
        let pool = pool.clone();
        async move { sqlx::query_scalar::<_, i64>(sql).fetch_one(pool.get_ref()).await.unwrap_or(0) }
    };
    let jobs = sqlx::query("SELECT status, COUNT(*) FROM jobs GROUP BY status")
        .fetch_all(pool.get_ref())
        .await?
        .into_iter()
        .map(|r| (r.get::<String, _>(0), serde_json::json!(r.get::<i64, _>(1))))
        .collect::<serde_json::Map<_, _>>();
    let history = sqlx::query(
        "SELECT previous_mode, new_mode, changed_by, changed_at, reason
         FROM crypto_mode_audit ORDER BY changed_at DESC LIMIT 20"
    )
    .fetch_all(pool.get_ref())
    .await?
    .into_iter()
    .map(|r| serde_json::json!({
        "previous_mode": r.get::<String, _>(0),
        "new_mode": r.get::<String, _>(1),
        "changed_by": r.get::<String, _>(2),
        "changed_at": r.get::<String, _>(3),
        "reason": r.get::<Option<String>, _>(4),
    }))
    .collect::<Vec<_>>();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "generated_at": Utc::now().to_rfc3339(),
        "engine": { "name": env!("CARGO_PKG_NAME"), "version": env!("CARGO_PKG_VERSION") },
        "crypto_mode": crate::jobs::current_crypto_mode(pool.get_ref()).await,
        "counts": {
            "users": count("SELECT COUNT(*) FROM users").await,
            "messages": count("SELECT COUNT(*) FROM messages").await,
            "active_keypairs": count("SELECT COUNT(*) FROM keypairs WHERE is_active = 1").await,
        },
        "jobs": jobs,
        "crypto_mode_history": history,
        "providers": crate::manifest::providers(),
    })))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin")
            .route("/crypto-mode", web::get().to(get_crypto_mode))
            .route("/crypto-mode", web::post().to(set_crypto_mode))
            .route("/crypto-mode/history", web::get().to(get_crypto_mode_history))
            .route("/stats", web::get().to(get_system_stats))
            .route("/system-report", web::get().to(get_system_report))
    );
}


