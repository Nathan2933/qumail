use serde::Deserialize;
use std::env;
use std::path::PathBuf;

/// Every setting the service uses. All of them come from environment
/// variables (see `.env.example`); nothing here is hardcoded at call sites.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub db_max_connections: u32,
    pub jwt_secret: String,
    pub jwt_ttl_hours: i64,
    pub key_rotation_days: u32,

    pub admin_username: String,
    pub admin_password: String,
    pub admin_jwt_secret: String,

    /// Comma separated list, or "*" for any origin.
    pub cors_allowed_origins: Vec<String>,

    /// Base URL for the links the API returns, e.g. `http://localhost:8080`.
    /// Used for callbacks always, and for responses when PUBLIC_BASE_URL is
    /// set; otherwise responses use the host the client called.
    pub public_base_url: String,
    pub public_base_url_fixed: bool,
    pub storage_dir: PathBuf,
    pub link_signing_secret: String,
    pub link_ttl_seconds: i64,
    pub max_upload_bytes: usize,

    pub callback_signing_secret: String,
    pub callback_timeout_seconds: u64,
    pub callback_max_attempts: u32,
    pub file_url_timeout_seconds: u64,

    pub max_concurrent_jobs: usize,
    pub benchmark_max_iterations: u32,
    pub benchmark_default_iterations: u32,
    pub benchmark_csv_path: PathBuf,

    pub idempotency_ttl_hours: i64,

    /// `json` (default) or `pretty`.
    pub log_format: String,
}

fn var(name: &str, default: &str) -> String {
    env::var(name)
        .map(|v| v.trim().to_string())
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn parsed<T: std::str::FromStr>(name: &str, default: T) -> Result<T, String> {
    match env::var(name) {
        Ok(raw) if !raw.trim().is_empty() => raw
            .trim()
            .parse()
            .map_err(|_| format!("{} has an invalid value: {:?}", name, raw)),
        _ => Ok(default),
    }
}

impl Config {
    /// Base URL for links in a response to `req`.
    pub fn base_url_for(&self, req: &actix_web::HttpRequest) -> String {
        if self.public_base_url_fixed {
            return self.public_base_url.clone();
        }
        let info = req.connection_info();
        format!("{}://{}", info.scheme(), info.host())
    }

    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let host = var("HOST", "0.0.0.0");
        // Backend port (Docker / PaaS set PORT; local default matches START_QUMAIL.bat)
        let port: u16 = parsed("PORT", 8081)?;

        let database_url = {
            let url = var("DATABASE_URL", "sqlite:qumail.db");
            // SQLite URLs need forward slashes, not backslashes
            if url.starts_with("sqlite://") {
                url.replace('\\', "/")
            } else if url.starts_with("sqlite:") {
                url
            } else {
                format!("sqlite:{}", url)
            }
        };

        let cors_allowed_origins = var("CORS_ALLOWED_ORIGINS", "*")
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let public_base_url = var("PUBLIC_BASE_URL", &format!("http://localhost:{}", port))
            .trim_end_matches('/')
            .to_string();

        Ok(Config {
            host,
            port,
            database_url,
            db_max_connections: parsed("DB_MAX_CONNECTIONS", 5)?,
            jwt_secret: var("JWT_SECRET", "dev-secret-change-in-production"),
            jwt_ttl_hours: parsed("JWT_TTL_HOURS", 24)?,
            key_rotation_days: parsed("KEY_ROTATION_DAYS", 30)?,

            admin_username: var("ADMIN_USERNAME", "systemadmin"),
            admin_password: var("ADMIN_PASSWORD", "Admin@QuMail2025!"),
            admin_jwt_secret: var("ADMIN_JWT_SECRET", "dev-admin-secret-change-in-production"),

            cors_allowed_origins,

            public_base_url,
            public_base_url_fixed: env::var("PUBLIC_BASE_URL").map(|v| !v.trim().is_empty()).unwrap_or(false),
            storage_dir: PathBuf::from(var("STORAGE_DIR", "storage")),
            link_signing_secret: var("LINK_SIGNING_SECRET", "dev-link-secret-change-in-production"),
            link_ttl_seconds: parsed("LINK_TTL_SECONDS", 3600)?,
            max_upload_bytes: parsed("MAX_UPLOAD_BYTES", 10 * 1024 * 1024)?,

            callback_signing_secret: var(
                "CALLBACK_SIGNING_SECRET",
                "dev-callback-secret-change-in-production",
            ),
            callback_timeout_seconds: parsed("CALLBACK_TIMEOUT_SECONDS", 10)?,
            callback_max_attempts: parsed("CALLBACK_MAX_ATTEMPTS", 3)?,
            file_url_timeout_seconds: parsed("FILE_URL_TIMEOUT_SECONDS", 30)?,

            max_concurrent_jobs: parsed("MAX_CONCURRENT_JOBS", 2)?,
            benchmark_max_iterations: parsed("BENCHMARK_MAX_ITERATIONS", 500)?,
            benchmark_default_iterations: parsed("BENCHMARK_DEFAULT_ITERATIONS", 20)?,
            benchmark_csv_path: PathBuf::from(var(
                "BENCHMARK_CSV_PATH",
                "benchmark_results_final.csv",
            )),

            idempotency_ttl_hours: parsed("IDEMPOTENCY_TTL_HOURS", 24)?,

            log_format: var("LOG_FORMAT", "json"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The only test in the crate that touches these variables.
    #[test]
    fn p6_settings_come_from_the_environment() {
        env::set_var("MAX_CONCURRENT_JOBS", "7");
        env::set_var("STORAGE_DIR", "/tmp/qumail-test-storage");
        env::set_var("ADMIN_USERNAME", "root-from-env");
        env::set_var("PUBLIC_BASE_URL", "https://qumail.example.test/");
        let config = Config::from_env().unwrap();
        assert_eq!(config.max_concurrent_jobs, 7);
        assert_eq!(config.storage_dir, PathBuf::from("/tmp/qumail-test-storage"));
        assert_eq!(config.admin_username, "root-from-env");
        assert_eq!(config.public_base_url, "https://qumail.example.test");

        env::set_var("MAX_CONCURRENT_JOBS", "lots");
        assert!(Config::from_env().is_err(), "bad numbers are reported, not ignored");

        for name in ["MAX_CONCURRENT_JOBS", "STORAGE_DIR", "ADMIN_USERNAME", "PUBLIC_BASE_URL"] {
            env::remove_var(name);
        }
    }
}
