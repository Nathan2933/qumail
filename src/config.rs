use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub key_rotation_days: u32,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        // Simplified, robust config loader for demo:
        // - Uses fixed, known-good defaults for numeric values
        // - Avoids ParseIntError issues from environment variables

        let host = env::var("HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_string())
            .trim()
            .to_string();

        // Backend port (Docker / PaaS set PORT; local default matches START_QUMAIL.bat)
        let port: u16 = env::var("PORT")
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(8081);

        // Fixed key rotation period (days)
        let key_rotation_days: u32 = 30;

        let database_url = {
            let url = env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:qumail.db".to_string())
                .trim()
                .to_string();
            // Normalize Windows paths in SQLite URLs
            // SQLite URLs need forward slashes, not backslashes
            if url.starts_with("sqlite://") {
                // Absolute path: sqlite:///C:/path/to/db.db
                url.replace('\\', "/")
            } else if url.starts_with("sqlite:") {
                // Relative path: sqlite:qumail.db (keep as is)
                url
            } else {
                // If no prefix, assume relative path
                format!("sqlite:{}", url)
            }
        };

        Ok(Config {
            host,
            port,
            database_url,
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-secret-change-in-production".to_string())
                .trim()
                .to_string(),
            key_rotation_days,
        })
    }
}

