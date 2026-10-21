use actix_web::{web, HttpResponse, Responder};
use sqlx::{SqlitePool, Row};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::SaltString;
use rand_core::OsRng;
use uuid::Uuid;
use chrono::{Utc, TimeZone, Duration};
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Serialize, Deserialize};

use crate::models::user::{CreateUserRequest, LoginRequest, AuthResponse, User, UserResponse};
use crate::error::{AppError, Result};
use crate::crypto::HybridCrypto;
use crate::config::Config;

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,  // user id
    email: String,
    exp: i64,     // expiration time
}

fn generate_jwt(user_id: &Uuid, email: &str, secret: &str, ttl_hours: i64) -> Result<String> {
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(ttl_hours))
        .ok_or(AppError::Internal)?
        .timestamp();

    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref())
    ).map_err(|_| AppError::Internal)?;

    Ok(token)
}

async fn register(
    pool: web::Data<SqlitePool>,
    config: web::Data<Config>,
    req: web::Json<CreateUserRequest>
) -> Result<impl Responder> {
    if req.username.trim().is_empty() || req.email.trim().is_empty() || req.password.is_empty() {
        return Err(AppError::coded(
            actix_web::http::StatusCode::BAD_REQUEST,
            "MISSING_FIELD",
            "username, email and password are required",
        ));
    }

    // Hash password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|_| AppError::Internal)?
        .to_string();

    // Create user
    let user_id = Uuid::new_v4();
    let user_id_str = user_id.to_string();
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(&user_id_str)
    .bind(&req.username)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&now_str)
    .bind(&now_str)
    .execute(pool.get_ref())
    .await?;

    let user = User {
        id: user_id,
        username: req.username.clone(),
        email: req.email.clone(),
        password_hash,
        created_at: now,
        updated_at: now,
    };

    // Generate PQC keypair for user
    let hybrid = HybridCrypto::new()?;
    let (public_key, secret_key) = hybrid.generate_hybrid_keypair()?;

    // Store keys
    let key_id = Uuid::new_v4();
    let key_id_str = key_id.to_string();
    let expires_at = now + chrono::Duration::days(config.key_rotation_days as i64);
    let expires_at_str = expires_at.to_rfc3339();

    sqlx::query(
        "INSERT INTO keypairs (id, user_id, pqc_kem_public, pqc_kem_secret, 
         classical_kem_public, classical_kem_secret, pqc_sig_public, pqc_sig_secret,
         classical_sig_public, classical_sig_secret, created_at, expires_at, is_active)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&key_id_str)
    .bind(&user_id_str)
    .bind(public_key.pqc_kem)
    .bind(secret_key.pqc_kem)
    .bind(public_key.classical_kem)
    .bind(secret_key.classical_kem)
    .bind(public_key.pqc_sig)
    .bind(secret_key.pqc_sig)
    .bind(public_key.classical_sig)
    .bind(secret_key.classical_sig)
    .bind(&now_str)
    .bind(&expires_at_str)
    .bind(1) // SQLite uses 1 for true
    .execute(pool.get_ref())
    .await?;

    // Generate JWT token
    let token = generate_jwt(&user.id, &user.email, &config.jwt_secret, config.jwt_ttl_hours)?;

    Ok(HttpResponse::Created().json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}

async fn login(
    pool: web::Data<SqlitePool>,
    config: web::Data<Config>,
    req: web::Json<LoginRequest>
) -> Result<impl Responder> {
    // Get user (manual mapping for SQLite)
    let row = sqlx::query(
        "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE email = ?"
    )
    .bind(&req.email)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| AppError::Auth("Invalid credentials".to_string()))?;
    
    let id_str: String = row.get(0);
    let user = User {
        id: Uuid::parse_str(&id_str).map_err(|_| AppError::Internal)?,
        username: row.get(1),
        email: row.get(2),
        password_hash: row.get(3),
        created_at: chrono::DateTime::parse_from_rfc3339(row.get::<String, _>(4).as_str())
            .map_err(|_| AppError::Internal)?
            .with_timezone(&Utc),
        updated_at: chrono::DateTime::parse_from_rfc3339(row.get::<String, _>(5).as_str())
            .map_err(|_| AppError::Internal)?
            .with_timezone(&Utc),
    };

    // Verify password
    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| AppError::Internal)?;
    
    Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Auth("Invalid credentials".to_string()))?;

    // Generate JWT token
    let token = generate_jwt(&user.id, &user.email, &config.jwt_secret, config.jwt_ttl_hours)?;

    Ok(HttpResponse::Ok().json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
    );
}

