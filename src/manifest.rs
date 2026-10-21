//! Output manifest attached to every message send and every job result.
//!
//! It records what produced the output: engine version, the algorithms and
//! the libraries (with exact versions) behind them, the settings used, the
//! seed, timings, a cost estimate, warnings and licences.

use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize)]
pub struct Provider {
    pub algorithm: &'static str,
    pub role: &'static str,
    pub library: &'static str,
    pub version: &'static str,
    pub license: &'static str,
}

pub fn providers() -> Vec<Provider> {
    vec![
        Provider {
            algorithm: "ML-KEM-768 (Kyber768)",
            role: "key encapsulation",
            library: "pqc_kyber",
            version: env!("QUMAIL_DEP_PQC_KYBER_VERSION"),
            license: "MIT OR Apache-2.0",
        },
        Provider {
            algorithm: "ML-DSA-65 (Dilithium3)",
            role: "signature",
            library: "pqc_dilithium",
            version: env!("QUMAIL_DEP_PQC_DILITHIUM_VERSION"),
            license: "MIT OR Apache-2.0",
        },
        Provider {
            algorithm: "ECDH P-384",
            role: "key agreement (classical half of the hybrid KEM)",
            library: "ring",
            version: env!("QUMAIL_DEP_RING_VERSION"),
            license: "Apache-2.0 AND ISC",
        },
        Provider {
            algorithm: "ECDSA P-384 / SHA-384",
            role: "signature (classical half of the hybrid signature)",
            library: "ring",
            version: env!("QUMAIL_DEP_RING_VERSION"),
            license: "Apache-2.0 AND ISC",
        },
        Provider {
            algorithm: "AES-256-GCM",
            role: "payload encryption",
            library: "ring",
            version: env!("QUMAIL_DEP_RING_VERSION"),
            license: "Apache-2.0 AND ISC",
        },
        Provider {
            algorithm: "SHA-384 secret combiner (qumail-hybrid-v1)",
            role: "combines the PQC and classical shared secrets",
            library: "ring",
            version: env!("QUMAIL_DEP_RING_VERSION"),
            license: "Apache-2.0 AND ISC",
        },
    ]
}

#[derive(Debug, Clone, Serialize)]
pub struct Manifest {
    pub engine: Value,
    pub crypto_mode: String,
    pub providers: Vec<Provider>,
    pub settings: Value,
    pub seed: Option<u64>,
    pub timings_ms: Value,
    pub cost_estimate: Value,
    pub warnings: Vec<String>,
    pub licenses: Value,
    pub created_at: String,
}

pub struct ManifestBuilder {
    crypto_mode: String,
    settings: Value,
    seed: Option<u64>,
    timings: serde_json::Map<String, Value>,
    bytes_in: u64,
    bytes_out: u64,
    warnings: Vec<String>,
}

impl ManifestBuilder {
    pub fn new(crypto_mode: &str) -> Self {
        let mut warnings = Vec::new();
        if crypto_mode != "Hybrid" {
            warnings.push(format!(
                "crypto_mode is set to {} but QuMail always runs the hybrid (PQC + classical) scheme; the mode is recorded only",
                crypto_mode
            ));
        }
        Self {
            crypto_mode: crypto_mode.to_string(),
            settings: json!({}),
            seed: None,
            timings: serde_json::Map::new(),
            bytes_in: 0,
            bytes_out: 0,
            warnings,
        }
    }

    pub fn settings(mut self, settings: Value) -> Self {
        self.settings = settings;
        self
    }

    pub fn seed(mut self, seed: Option<u64>) -> Self {
        self.seed = seed;
        self
    }

    pub fn timing(&mut self, name: &str, ms: f64) {
        self.timings.insert(name.to_string(), json!((ms * 1000.0).round() / 1000.0));
    }

    pub fn bytes(&mut self, bytes_in: u64, bytes_out: u64) {
        self.bytes_in += bytes_in;
        self.bytes_out += bytes_out;
    }

    pub fn warn(&mut self, warning: impl Into<String>) {
        self.warnings.push(warning.into());
    }

    pub fn build(self) -> Manifest {
        let cpu_ms: f64 = self.timings.values().filter_map(|v| v.as_f64()).sum();
        let mut licenses = serde_json::Map::new();
        let own_license = env!("CARGO_PKG_LICENSE");
        licenses.insert(
            "qumail".into(),
            json!(if own_license.is_empty() { "unspecified (no license field in Cargo.toml)" } else { own_license }),
        );
        for p in providers() {
            licenses.insert(p.library.into(), json!(p.license));
        }
        Manifest {
            engine: json!({
                "name": env!("CARGO_PKG_NAME"),
                "version": env!("CARGO_PKG_VERSION"),
                "build": std::env::var("QUMAIL_BUILD_ID").unwrap_or_else(|_| "dev".to_string()),
                "http": format!("actix-web {}", env!("QUMAIL_DEP_ACTIX_WEB_VERSION")),
                "database": format!("sqlx {} (SQLite)", env!("QUMAIL_DEP_SQLX_VERSION")),
            }),
            crypto_mode: self.crypto_mode,
            providers: providers(),
            settings: self.settings,
            seed: self.seed,
            timings_ms: Value::Object(self.timings),
            cost_estimate: json!({
                "cpu_ms": (cpu_ms * 1000.0).round() / 1000.0,
                "bytes_in": self.bytes_in,
                "bytes_out": self.bytes_out,
                "currency_cost": 0.0,
                "note": "Self-hosted: there are no paid providers, so the money cost is zero; cpu_ms is the measured crypto time.",
            }),
            warnings: self.warnings,
            licenses: Value::Object(licenses),
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}
