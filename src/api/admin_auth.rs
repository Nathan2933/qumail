/*!
 * Separate Admin Authentication System
 * 
 * Admin credentials are hardcoded and separate from regular users
 */

use actix_web::{web, HttpResponse, Responder};
use serde::{Serialize, Deserialize};
use chrono::{Utc, Duration};
use jsonwebtoken::{encode, Header, EncodingKey};

use crate::error::{AppError, Result};

// Hardcoded admin credentials (separate from regular users)
const ADMIN_USERNAME: &str = "systemadmin";
const ADMIN_PASSWORD: &str = "Admin@QuMail2025!";

#[derive(Debug, Deserialize)]
struct AdminLoginRequest {
    username: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct AdminLoginResponse {
    token: String,
    message: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AdminClaims {
    sub: String,  // admin ID
    role: String, // "system_admin"
    exp: i64,     // expiration
}

/// Admin login endpoint (separate from regular user login)
async fn admin_login(
    req: web::Json<AdminLoginRequest>,
) -> Result<impl Responder> {
    // Verify admin credentials
    if req.username != ADMIN_USERNAME || req.password != ADMIN_PASSWORD {
        return Err(AppError::Auth("Invalid admin credentials".to_string()));
    }

    // Generate admin JWT token
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(24))
        .expect("valid timestamp")
        .timestamp();

    let claims = AdminClaims {
        sub: "system_admin".to_string(),
        role: "system_admin".to_string(),
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret("your-secret-key".as_ref())
    ).map_err(|e| AppError::Auth(format!("Token generation failed: {}", e)))?;

    Ok(HttpResponse::Ok().json(AdminLoginResponse {
        token,
        message: "Admin login successful".to_string(),
    }))
}

/// Get admin info
async fn admin_info() -> Result<impl Responder> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "username": ADMIN_USERNAME,
        "role": "system_admin",
        "permissions": [
            "manage_crypto_mode",
            "view_all_users",
            "view_all_messages",
            "view_system_stats",
            "manage_system_config"
        ]
    })))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/admin-auth")
            .route("/login", web::post().to(admin_login))
            .route("/info", web::get().to(admin_info))
    );
}

