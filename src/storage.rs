//! File storage for job inputs and outputs.
//!
//! Files live under `STORAGE_DIR` and leave the service only through signed
//! download links: `GET /api/v1/files/{key}?expires=<unix>&signature=<hex>`,
//! where the signature is HMAC-SHA256 over `"{key}\n{expires}"` with
//! `LINK_SIGNING_SECRET`. Links stop working after `LINK_TTL_SECONDS`.

use std::path::{Path, PathBuf};

use actix_web::http::StatusCode;
use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::config::Config;
use crate::error::{AppError, Result};

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone)]
pub struct Storage {
    dir: PathBuf,
    secret: String,
    ttl_seconds: i64,
}

impl Storage {
    pub fn from_config(config: &Config) -> Self {
        Self {
            dir: config.storage_dir.clone(),
            secret: config.link_signing_secret.clone(),
            ttl_seconds: config.link_ttl_seconds,
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_for(&self, key: &str) -> Result<PathBuf> {
        validate_key(key)?;
        Ok(key.split('/').fold(self.dir.clone(), |p, part| p.join(part)))
    }

    pub async fn put(&self, key: &str, bytes: &[u8]) -> Result<()> {
        let path = self.path_for(key)?;
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(storage_error)?;
        }
        tokio::fs::write(&path, bytes).await.map_err(storage_error)
    }

    pub async fn get(&self, key: &str) -> Result<Vec<u8>> {
        let path = self.path_for(key)?;
        match tokio::fs::read(&path).await {
            Ok(bytes) => Ok(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(AppError::coded(
                StatusCode::NOT_FOUND,
                "FILE_NOT_FOUND",
                format!("No stored file at {}", key),
            )),
            Err(e) => Err(storage_error(e)),
        }
    }

    /// Used by `/ready`: writes and removes a small probe file.
    pub async fn check_writable(&self) -> Result<()> {
        tokio::fs::create_dir_all(&self.dir).await.map_err(storage_error)?;
        let probe = self.dir.join(".ready-probe");
        tokio::fs::write(&probe, b"ok").await.map_err(storage_error)?;
        let _ = tokio::fs::remove_file(&probe).await;
        Ok(())
    }

    fn sign(&self, key: &str, expires: i64) -> String {
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes()).expect("HMAC accepts any key length");
        mac.update(format!("{}\n{}", key, expires).as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn signed_url(&self, base_url: &str, key: &str) -> String {
        let expires = chrono::Utc::now().timestamp() + self.ttl_seconds;
        format!(
            "{}/api/v1/files/{}?expires={}&signature={}",
            base_url,
            key,
            expires,
            self.sign(key, expires)
        )
    }

    pub fn verify(&self, key: &str, expires: i64, signature: &str) -> Result<()> {
        let Ok(given) = hex::decode(signature) else {
            return Err(bad_link("The download link signature is malformed"));
        };
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes()).expect("HMAC accepts any key length");
        mac.update(format!("{}\n{}", key, expires).as_bytes());
        if mac.verify_slice(&given).is_err() {
            return Err(bad_link("The download link signature does not match"));
        }
        if chrono::Utc::now().timestamp() > expires {
            return Err(AppError::coded(StatusCode::FORBIDDEN, "LINK_EXPIRED", "This download link has expired")
                .with_details(serde_json::json!({ "expired_at": expires })));
        }
        Ok(())
    }
}

/// Keys are `/`-separated segments of `[A-Za-z0-9._-]`, never `.` or `..`.
pub fn validate_key(key: &str) -> Result<()> {
    let ok = !key.is_empty()
        && key.len() <= 512
        && key.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && part.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        });
    if ok {
        Ok(())
    } else {
        Err(AppError::coded(StatusCode::BAD_REQUEST, "INVALID_FILE_KEY", "Invalid file key"))
    }
}

/// Turns an uploaded file name into something safe to use as a key segment.
pub fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .take(100)
        .collect();
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() { "file".to_string() } else { cleaned }
}

fn bad_link(message: &str) -> AppError {
    AppError::coded(StatusCode::FORBIDDEN, "INVALID_LINK_SIGNATURE", message)
}

fn storage_error(e: std::io::Error) -> AppError {
    AppError::coded(StatusCode::SERVICE_UNAVAILABLE, "STORAGE_UNAVAILABLE", format!("File storage error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_cannot_escape_the_storage_dir() {
        assert!(validate_key("jobs/abc/results.csv").is_ok());
        assert!(validate_key("../etc/passwd").is_err());
        assert!(validate_key("jobs//x").is_err());
        assert!(validate_key("jobs/a b").is_err());
        assert_eq!(safe_file_name("../../evil name.txt"), "evil_name.txt");
        assert_eq!(safe_file_name(".."), "file");
    }
}
