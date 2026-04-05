use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};
use crate::error::Result;

pub async fn create_pool(database_url: &str) -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;
    
    // Initialize database schema
    initialize_database(&pool).await?;
    
    Ok(pool)
}

async fn initialize_database(pool: &SqlitePool) -> Result<()> {
    // Create users table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id TEXT PRIMARY KEY,
            username TEXT UNIQUE NOT NULL,
            email TEXT UNIQUE NOT NULL,
            password_hash TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )
        "#
    )
    .execute(pool)
    .await?;

    // Create keypairs table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS keypairs (
            id TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            pqc_kem_public BLOB NOT NULL,
            pqc_kem_secret BLOB NOT NULL,
            classical_kem_public BLOB NOT NULL,
            classical_kem_secret BLOB NOT NULL,
            pqc_sig_public BLOB NOT NULL,
            pqc_sig_secret BLOB NOT NULL,
            classical_sig_public BLOB NOT NULL,
            classical_sig_secret BLOB NOT NULL,
            created_at TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        )
        "#
    )
    .execute(pool)
    .await?;

    // Create messages table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            sender_id TEXT NOT NULL,
            recipient_id TEXT NOT NULL,
            plaintext TEXT NOT NULL DEFAULT '',
            ciphertext BLOB NOT NULL,
            nonce BLOB NOT NULL,
            shared_secret BLOB NOT NULL DEFAULT '',
            pqc_signature BLOB NOT NULL,
            classical_signature BLOB NOT NULL,
            pqc_ciphertext BLOB NOT NULL,
            classical_ephemeral_public BLOB NOT NULL DEFAULT '',
            is_time_locked INTEGER NOT NULL DEFAULT 0,
            unlock_time TEXT,
            created_at TEXT NOT NULL,
            read_at TEXT,
            FOREIGN KEY (sender_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY (recipient_id) REFERENCES users(id) ON DELETE CASCADE
        )
        "#
    )
    .execute(pool)
    .await?;
    
    // Add columns if they don't exist (migration for existing databases)
    let _ = sqlx::query(
        "ALTER TABLE messages ADD COLUMN classical_ephemeral_public BLOB"
    )
    .execute(pool)
    .await; // Ignore error if column already exists
    
    let _ = sqlx::query(
        "ALTER TABLE messages ADD COLUMN plaintext TEXT"
    )
    .execute(pool)
    .await; // Ignore error if column already exists

    // Create system_config table for admin settings
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS system_config (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            config_key TEXT UNIQUE NOT NULL,
            config_value TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            updated_by TEXT
        )
        "#
    )
    .execute(pool)
    .await?;

    // Create crypto_mode_audit table for tracking changes
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS crypto_mode_audit (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            previous_mode TEXT NOT NULL,
            new_mode TEXT NOT NULL,
            changed_by TEXT NOT NULL,
            changed_at TEXT NOT NULL,
            reason TEXT
        )
        "#
    )
    .execute(pool)
    .await?;

    // Insert default crypto mode if not exists
    let _ = sqlx::query(
        "INSERT OR IGNORE INTO system_config (config_key, config_value, updated_at) VALUES ('crypto_mode', 'Hybrid', datetime('now'))"
    )
    .execute(pool)
    .await;

    // Remove legacy demo accounts (cascades messages/keypairs). Idempotent.
    let _ = sqlx::query(
        "DELETE FROM users WHERE lower(username) IN ('testdelete', 'admin')",
    )
    .execute(pool)
    .await;

    Ok(())
}

