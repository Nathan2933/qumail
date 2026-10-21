//! Background jobs.
//!
//! `POST /api/v1/jobs/benchmark` and `POST /api/v1/jobs/encrypt-file` return
//! `202 {job_id}` straight away. The work runs on a tokio task (crypto work on
//! the blocking pool), at most `MAX_CONCURRENT_JOBS` at a time. Progress and
//! results are kept in the `jobs` table and read back with
//! `GET /api/v1/jobs/{id}`.
//!
//! When a job has a `callback_url`, the final job document is POSTed there,
//! signed with HMAC-SHA256 over `"{timestamp}.{body}"` using
//! `CALLBACK_SIGNING_SECRET`:
//!
//! ```text
//! X-QuMail-Timestamp: 1730000000
//! X-QuMail-Signature: sha256=<hex>
//! ```

use std::sync::Arc;
use std::time::{Duration, Instant};

use actix_web::http::StatusCode;
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::{rngs::StdRng, Rng, RngCore, SeedableRng};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{Row, SqlitePool};
use tokio::sync::Semaphore;
use tracing::{info, warn, Instrument};
use uuid::Uuid;

use crate::config::Config;
use crate::crypto::hybrid::{HybridPublicKey, HybridSecretKey};
use crate::crypto::{mldsa, mlkem, utils, HybridCrypto, MLDSA, MLKEM};
use crate::error::{AppError, Result};
use crate::manifest::ManifestBuilder;
use crate::storage::{safe_file_name, Storage};

type HmacSha256 = Hmac<Sha256>;

pub const STATUSES: [&str; 4] = ["queued", "running", "succeeded", "failed"];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchmarkRequest {
    pub iterations: Option<u32>,
    pub payload_bytes: Option<usize>,
    pub seed: Option<u64>,
    pub callback_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EncryptFileRequest {
    pub recipient_email: String,
    pub sender_email: Option<String>,
    /// Set when the file comes as a URL instead of an upload.
    pub file_url: Option<String>,
    /// Set when the file was uploaded; it is already in storage under this key.
    pub input_key: Option<String>,
    pub file_name: Option<String>,
    pub callback_url: Option<String>,
}

#[derive(Debug, Clone)]
pub enum JobSpec {
    Benchmark(BenchmarkRequest),
    EncryptFile(EncryptFileRequest),
}

impl JobSpec {
    fn kind(&self) -> &'static str {
        match self {
            JobSpec::Benchmark(_) => "benchmark",
            JobSpec::EncryptFile(_) => "encrypt_file",
        }
    }

    fn callback_url(&self) -> Option<&str> {
        match self {
            JobSpec::Benchmark(r) => r.callback_url.as_deref(),
            JobSpec::EncryptFile(r) => r.callback_url.as_deref(),
        }
    }

    fn request_json(&self) -> Value {
        match self {
            JobSpec::Benchmark(r) => serde_json::to_value(r).unwrap_or_default(),
            JobSpec::EncryptFile(r) => serde_json::to_value(r).unwrap_or_default(),
        }
    }
}

/// A file a job produced, kept in storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredFile {
    key: String,
    size_bytes: u64,
    content_type: String,
}

#[derive(Clone)]
pub struct JobRunner {
    pool: SqlitePool,
    config: Config,
    storage: Storage,
    http: reqwest::Client,
    permits: Arc<Semaphore>,
}

pub fn validate_url(field: &'static str, raw: &str) -> Result<()> {
    let code = if field == "callback_url" { "INVALID_CALLBACK_URL" } else { "INVALID_FILE_URL" };
    match reqwest::Url::parse(raw) {
        Ok(url) if matches!(url.scheme(), "http" | "https") && url.host().is_some() => Ok(()),
        _ => Err(AppError::coded(StatusCode::BAD_REQUEST, code, format!("{} must be an absolute http(s) URL", field))
            .with_details(json!({ "field": field, "value": raw }))),
    }
}

impl JobRunner {
    pub fn new(pool: SqlitePool, config: Config, storage: Storage) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.callback_timeout_seconds.max(config.file_url_timeout_seconds)))
            .build()
            .expect("HTTP client builds with static settings");
        let permits = Arc::new(Semaphore::new(config.max_concurrent_jobs.max(1)));
        Self { pool, config, storage, http, permits }
    }

    /// Jobs that were queued or running when the process stopped will never
    /// finish. Mark them failed so clients are not left polling forever.
    pub async fn fail_interrupted_jobs(&self) -> Result<u64> {
        let error = json!({
            "code": "JOB_INTERRUPTED",
            "message": "The service restarted before this job finished. Submit it again.",
            "retryable": true,
            "details": {}
        });
        let now = chrono::Utc::now().to_rfc3339();
        let done = sqlx::query(
            "UPDATE jobs SET status = 'failed', error = ?, updated_at = ?, finished_at = ?
             WHERE status IN ('queued', 'running')",
        )
        .bind(error.to_string())
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(done.rows_affected())
    }

    pub fn validate(&self, spec: &JobSpec) -> Result<()> {
        if let Some(url) = spec.callback_url() {
            validate_url("callback_url", url)?;
        }
        match spec {
            JobSpec::Benchmark(r) => {
                if let Some(n) = r.iterations {
                    if n == 0 || n > self.config.benchmark_max_iterations {
                        return Err(AppError::coded(
                            StatusCode::BAD_REQUEST,
                            "INVALID_ITERATIONS",
                            format!("iterations must be between 1 and {}", self.config.benchmark_max_iterations),
                        )
                        .with_details(json!({ "field": "iterations", "max": self.config.benchmark_max_iterations })));
                    }
                }
                if let Some(n) = r.payload_bytes {
                    if n == 0 || n > self.config.max_upload_bytes {
                        return Err(AppError::coded(
                            StatusCode::BAD_REQUEST,
                            "INVALID_PAYLOAD_SIZE",
                            format!("payload_bytes must be between 1 and {}", self.config.max_upload_bytes),
                        ));
                    }
                }
            }
            JobSpec::EncryptFile(r) => {
                if r.recipient_email.trim().is_empty() {
                    return Err(AppError::coded(StatusCode::BAD_REQUEST, "MISSING_FIELD", "recipient_email is required")
                        .with_details(json!({ "field": "recipient_email" })));
                }
                match (&r.file_url, &r.input_key) {
                    (Some(url), None) => validate_url("file_url", url)?,
                    (None, Some(_)) => {}
                    _ => {
                        return Err(AppError::coded(
                            StatusCode::BAD_REQUEST,
                            "MISSING_FILE",
                            "Send the file as a multipart `file` field or give a `file_url`",
                        ))
                    }
                }
            }
        }
        Ok(())
    }

    /// Records the job and starts it. Returns the job id.
    pub async fn submit(&self, spec: JobSpec, correlation_id: &str) -> Result<String> {
        self.validate(&spec)?;
        let id = Uuid::new_v4().to_string();
        self.insert(&id, &spec, correlation_id).await?;
        self.start(id.clone(), spec, correlation_id.to_string());
        Ok(id)
    }

    /// Same as [`submit`] for callers that have already reserved the id
    /// (uploads are stored under the job id before the job is recorded).
    pub async fn submit_with_id(&self, id: String, spec: JobSpec, correlation_id: &str) -> Result<String> {
        self.validate(&spec)?;
        self.insert(&id, &spec, correlation_id).await?;
        self.start(id.clone(), spec, correlation_id.to_string());
        Ok(id)
    }

    async fn insert(&self, id: &str, spec: &JobSpec, correlation_id: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO jobs (id, kind, status, progress, request, callback_url, correlation_id, created_at, updated_at)
             VALUES (?, ?, 'queued', 0, ?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(spec.kind())
        .bind(spec.request_json().to_string())
        .bind(spec.callback_url())
        .bind(correlation_id)
        .bind(&now)
        .bind(&now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    fn start(&self, id: String, spec: JobSpec, correlation_id: String) {
        let runner = self.clone();
        let span = tracing::info_span!("job", job_id = %id, correlation_id = %correlation_id, kind = spec.kind());
        tokio::spawn(
            async move {
                let _permit = runner.permits.clone().acquire_owned().await;
                info!("job started");
                if let Err(e) = runner.mark_running(&id).await {
                    warn!(error = %e, "could not mark job running");
                }
                let outcome = match &spec {
                    JobSpec::Benchmark(r) => runner.run_benchmark(&id, r).await,
                    JobSpec::EncryptFile(r) => runner.run_encrypt_file(&id, r).await,
                };
                match outcome {
                    Ok(result) => {
                        info!("job succeeded");
                        let _ = runner.finish(&id, "succeeded", Some(result), None).await;
                    }
                    Err(e) => {
                        warn!(code = e.code(), error = %e, "job failed");
                        let error = json!({
                            "code": e.code(),
                            "message": e.to_string(),
                            "retryable": e.retryable(),
                            "details": {}
                        });
                        let _ = runner.finish(&id, "failed", None, Some(error)).await;
                    }
                }
                if let Some(url) = spec.callback_url() {
                    runner.send_callback(&id, url, &correlation_id).await;
                }
            }
            .instrument(span),
        );
    }

    async fn mark_running(&self, id: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query("UPDATE jobs SET status = 'running', started_at = ?, updated_at = ?, progress = 1 WHERE id = ?")
            .bind(&now)
            .bind(&now)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn progress(&self, id: &str, progress: u8) {
        let now = chrono::Utc::now().to_rfc3339();
        let _ = sqlx::query("UPDATE jobs SET progress = ?, updated_at = ? WHERE id = ? AND progress < ?")
            .bind(progress.min(99) as i64)
            .bind(&now)
            .bind(id)
            .bind(progress.min(99) as i64)
            .execute(&self.pool)
            .await;
    }

    async fn finish(&self, id: &str, status: &str, result: Option<Value>, error: Option<Value>) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE jobs SET status = ?, progress = ?, result = ?, error = ?, updated_at = ?, finished_at = ? WHERE id = ?",
        )
        .bind(status)
        .bind(if status == "succeeded" { 100 } else { 0 })
        .bind(result.map(|v| v.to_string()))
        .bind(error.map(|v| v.to_string()))
        .bind(&now)
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The job document returned by `GET /api/v1/jobs/{id}` and sent to callbacks.
    /// Download links are signed fresh on every read, under `base_url`.
    pub async fn view(&self, id: &str, base_url: &str) -> Result<Value> {
        let row = sqlx::query(
            "SELECT id, kind, status, progress, result, error, created_at, updated_at, started_at, finished_at, correlation_id
             FROM jobs WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            AppError::coded(StatusCode::NOT_FOUND, "JOB_NOT_FOUND", format!("No job with id {}", id))
                .with_details(json!({ "job_id": id }))
        })?;

        let parse = |raw: Option<String>| raw.and_then(|s| serde_json::from_str::<Value>(&s).ok());
        let mut result = parse(row.get(4));
        let error = parse(row.get(5));

        let mut file_links = serde_json::Map::new();
        if let Some(files) = result.as_mut().and_then(|r| r.get_mut("files")).and_then(|f| f.as_object_mut()) {
            for (name, file) in files.iter_mut() {
                if let Some(key) = file.get("key").and_then(|k| k.as_str()).map(str::to_string) {
                    let url = self.storage.signed_url(base_url, &key);
                    file["url"] = json!(url);
                    file_links.insert(name.clone(), json!(url));
                }
            }
        }

        Ok(json!({
            "job_id": row.get::<String, _>(0),
            "kind": row.get::<String, _>(1),
            "status": row.get::<String, _>(2),
            "progress": row.get::<i64, _>(3),
            "result": result,
            "error": error,
            "created_at": row.get::<String, _>(6),
            "updated_at": row.get::<String, _>(7),
            "started_at": row.get::<Option<String>, _>(8),
            "finished_at": row.get::<Option<String>, _>(9),
            "correlation_id": row.get::<Option<String>, _>(10),
            "links": {
                "self": format!("{}/api/v1/jobs/{}", base_url, id),
                "files": file_links,
            }
        }))
    }

    async fn send_callback(&self, id: &str, url: &str, correlation_id: &str) {
        let body = match self.view(id, &self.config.public_base_url).await {
            Ok(v) => v.to_string(),
            Err(e) => {
                warn!(error = %e, "could not build callback body");
                return;
            }
        };
        let attempts = self.config.callback_max_attempts.max(1);
        for attempt in 1..=attempts {
            let timestamp = chrono::Utc::now().timestamp().to_string();
            let signature = sign_callback(&self.config.callback_signing_secret, &timestamp, body.as_bytes());
            let sent = self
                .http
                .post(url)
                .timeout(Duration::from_secs(self.config.callback_timeout_seconds))
                .header("Content-Type", "application/json")
                .header("X-QuMail-Timestamp", &timestamp)
                .header("X-QuMail-Signature", format!("sha256={}", signature))
                .header("X-QuMail-Job-Id", id)
                .header("X-Correlation-Id", correlation_id)
                .body(body.clone())
                .send()
                .await;
            match sent {
                Ok(res) if res.status().is_success() => {
                    info!(attempt, status = res.status().as_u16(), "callback delivered");
                    return;
                }
                Ok(res) if res.status().is_client_error() => {
                    warn!(attempt, status = res.status().as_u16(), "callback rejected; not retrying");
                    return;
                }
                Ok(res) => warn!(attempt, status = res.status().as_u16(), "callback failed"),
                Err(e) => warn!(attempt, error = %e, "callback failed"),
            }
            if attempt < attempts {
                tokio::time::sleep(Duration::from_millis(500 * 2u64.pow(attempt - 1))).await;
            }
        }
    }

    // ---------------------------------------------------------------- benchmark

    async fn run_benchmark(&self, id: &str, req: &BenchmarkRequest) -> Result<Value> {
        let iterations = req.iterations.unwrap_or(self.config.benchmark_default_iterations).max(1);
        let payload_bytes = req.payload_bytes.unwrap_or(1024);
        // The seed fixes the payload bytes so runs can be compared. Keys and
        // nonces always come from the OS RNG.
        let seed = req.seed.unwrap_or_else(|| rand::thread_rng().gen());
        let mut payload = vec![0u8; payload_bytes];
        StdRng::seed_from_u64(seed).fill_bytes(&mut payload);
        let payload = Arc::new(payload);

        let crypto_mode = current_crypto_mode(&self.pool).await;
        let mut manifest = ManifestBuilder::new(&crypto_mode)
            .settings(json!({ "iterations": iterations, "payload_bytes": payload_bytes }))
            .seed(Some(seed));
        manifest.warn("The seed fixes the payload bytes only; keys and nonces always come from the OS random number generator.");

        let mut rows = Vec::new();
        for (index, op) in BENCH_OPS.iter().enumerate() {
            let payload = payload.clone();
            let stats = tokio::task::spawn_blocking(move || run_op(op, iterations, &payload))
                .await
                .map_err(|_| AppError::Internal)??;
            manifest.timing(op, stats.total_ms);
            rows.push(stats);
            self.progress(id, (((index + 1) * 90) / BENCH_OPS.len()) as u8 + 5).await;
        }

        let mut csv = String::from("operation,iterations,payload_bytes,avg_us,median_us,min_us,max_us,stddev_us\n");
        for r in &rows {
            csv.push_str(&format!(
                "{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3}\n",
                r.operation, r.iterations, payload_bytes, r.avg_us, r.median_us, r.min_us, r.max_us, r.stddev_us
            ));
        }
        let manifest = manifest.build();
        let summary = json!({ "operations": rows, "iterations": iterations, "payload_bytes": payload_bytes, "seed": seed });
        let report = json!({ "summary": summary, "manifest": manifest });

        let mut files = serde_json::Map::new();
        files.insert("results.csv".into(), self.store(id, "results.csv", csv.as_bytes(), "text/csv").await?);
        files.insert(
            "results.json".into(),
            self.store(id, "results.json", serde_json::to_vec_pretty(&report).unwrap_or_default().as_slice(), "application/json")
                .await?,
        );

        Ok(json!({ "summary": summary, "manifest": manifest, "files": files }))
    }

    // ------------------------------------------------------------- encrypt file

    async fn run_encrypt_file(&self, id: &str, req: &EncryptFileRequest) -> Result<Value> {
        let crypto_mode = current_crypto_mode(&self.pool).await;
        let mut manifest = ManifestBuilder::new(&crypto_mode).settings(json!({
            "recipient_email": req.recipient_email,
            "signed": req.sender_email.is_some(),
            "source": if req.file_url.is_some() { "file_url" } else { "upload" },
        }));

        let started = Instant::now();
        let (file_name, plaintext) = match (&req.input_key, &req.file_url) {
            (Some(key), _) => {
                let name = req.file_name.clone().unwrap_or_else(|| "file".into());
                (name, self.storage.get(key).await?)
            }
            (None, Some(url)) => self.download(url).await?,
            (None, None) => return Err(AppError::Validation("No input file".into())),
        };
        manifest.timing("fetch_input", started.elapsed().as_secs_f64() * 1000.0);
        self.progress(id, 25).await;

        let recipient_id: String = sqlx::query_scalar("SELECT id FROM users WHERE email = ?")
            .bind(&req.recipient_email)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| {
                AppError::coded(StatusCode::NOT_FOUND, "RECIPIENT_NOT_FOUND", "Recipient not found")
                    .with_details(json!({ "recipient_email": req.recipient_email }))
            })?;
        let keys = sqlx::query(
            "SELECT pqc_kem_public, classical_kem_public, pqc_sig_public, classical_sig_public
             FROM keypairs WHERE user_id = ? AND is_active = 1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(&recipient_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::coded(StatusCode::CONFLICT, "RECIPIENT_HAS_NO_KEYS", "Recipient has no active keys"))?;
        let recipient_pk = HybridPublicKey {
            pqc_kem: keys.get(0),
            classical_kem: keys.get(1),
            pqc_sig: keys.get(2),
            classical_sig: keys.get(3),
        };

        let sender = match &req.sender_email {
            Some(email) => {
                let row = sqlx::query(
                    "SELECT u.id, k.pqc_sig_secret, k.classical_sig_secret, k.pqc_sig_public, k.classical_sig_public
                     FROM users u JOIN keypairs k ON k.user_id = u.id AND k.is_active = 1
                     WHERE u.email = ? ORDER BY k.created_at DESC LIMIT 1",
                )
                .bind(email)
                .fetch_optional(&self.pool)
                .await?
                .ok_or_else(|| {
                    AppError::coded(StatusCode::NOT_FOUND, "SENDER_NOT_FOUND", "Sender not found")
                        .with_details(json!({ "sender_email": email }))
                })?;
                Some((
                    row.get::<String, _>(0),
                    HybridSecretKey { pqc_kem: vec![], classical_kem: vec![], pqc_sig: row.get(1), classical_sig: row.get(2) },
                    HybridPublicKey { pqc_kem: vec![], classical_kem: vec![], pqc_sig: row.get(3), classical_sig: row.get(4) },
                ))
            }
            None => None,
        };
        self.progress(id, 40).await;

        let input_len = plaintext.len() as u64;
        let sha256_plain = hex::encode(Sha256::digest(&plaintext));
        let crypto = tokio::task::spawn_blocking(move || -> Result<Value> {
            let hybrid = HybridCrypto::new()?;
            let t = Instant::now();
            let enc = hybrid.encapsulate(&recipient_pk)?;
            let encapsulate_ms = t.elapsed().as_secs_f64() * 1000.0;

            let t = Instant::now();
            let (ciphertext, nonce) = utils::encrypt_aes_gcm(&plaintext, &enc.combined_secret)?;
            let encrypt_ms = t.elapsed().as_secs_f64() * 1000.0;

            let (mut sign_ms, mut verify_ms, mut signatures, mut signature_ok) = (0.0, 0.0, Value::Null, None);
            if let Some((sender_id, sk, pk)) = &sender {
                let t = Instant::now();
                let (pqc_sig, classical_sig) = hybrid.hybrid_sign(&ciphertext, sk)?;
                sign_ms = t.elapsed().as_secs_f64() * 1000.0;
                let t = Instant::now();
                let status = hybrid.hybrid_verify(&ciphertext, &pqc_sig, &classical_sig, pk)?;
                verify_ms = t.elapsed().as_secs_f64() * 1000.0;
                signature_ok = Some(status.hybrid_mode);
                signatures = json!({
                    "sender_id": sender_id,
                    "ml_dsa_65": b64(&pqc_sig),
                    "ecdsa_p384": b64(&classical_sig),
                });
            }

            // Round-trip check with the same secret the message path uses.
            let t = Instant::now();
            let roundtrip = utils::decrypt_aes_gcm(&ciphertext, &enc.combined_secret, &nonce)
                .map(|p| p == plaintext)
                .unwrap_or(false);
            let check_ms = t.elapsed().as_secs_f64() * 1000.0;

            Ok(json!({
                "bundle": {
                    "format": "qumail-encrypted-file-v1",
                    "kem": "ML-KEM-768 + ECDH P-384, SHA-384 combiner",
                    "cipher": "AES-256-GCM",
                    "pqc_ciphertext": b64(&enc.pqc_ciphertext),
                    "classical_ephemeral_public": b64(&enc.classical_ephemeral_public),
                    "nonce": b64(&nonce),
                    "ciphertext": b64(&ciphertext),
                    "signatures": signatures,
                },
                "ciphertext_len": ciphertext.len(),
                "roundtrip_ok": roundtrip,
                "signature_ok": signature_ok,
                "timings": {
                    "hybrid_encapsulate": encapsulate_ms,
                    "aes_gcm_encrypt": encrypt_ms,
                    "hybrid_sign": sign_ms,
                    "hybrid_verify": verify_ms,
                    "roundtrip_check": check_ms,
                }
            }))
        })
        .await
        .map_err(|_| AppError::Internal)??;
        self.progress(id, 80).await;

        if crypto["roundtrip_ok"] != json!(true) {
            return Err(AppError::coded(StatusCode::INTERNAL_SERVER_ERROR, "ROUNDTRIP_FAILED", "The encrypted file did not decrypt back to the input")
                .with_retryable(false));
        }
        for (name, ms) in crypto["timings"].as_object().cloned().unwrap_or_default() {
            manifest.timing(&name, ms.as_f64().unwrap_or(0.0));
        }
        if req.sender_email.is_none() {
            manifest.warn("No sender_email was given, so the bundle is encrypted but not signed.");
        }
        manifest.warn(
            "The recipient's side of the classical ECDH step is not implemented yet (see HybridCrypto::decapsulate), \
             so the bundle cannot be opened offline with the recipient's keys alone.",
        );

        let mut bundle = crypto["bundle"].clone();
        bundle["recipient_id"] = json!(recipient_id);
        bundle["file_name"] = json!(file_name);
        bundle["plaintext_sha256"] = json!(sha256_plain);
        bundle["plaintext_bytes"] = json!(input_len);
        let bundle_bytes = serde_json::to_vec_pretty(&bundle).unwrap_or_default();
        manifest.bytes(input_len, bundle_bytes.len() as u64);
        let manifest = manifest.build();

        let summary = json!({
            "file_name": file_name,
            "plaintext_bytes": input_len,
            "plaintext_sha256": sha256_plain,
            "ciphertext_bytes": crypto["ciphertext_len"],
            "recipient_id": recipient_id,
            "signed": req.sender_email.is_some(),
            "signature_ok": crypto["signature_ok"],
            "roundtrip_ok": true,
        });
        let bundle_name = format!("{}.qumail.json", safe_file_name(&file_name));
        let mut files = serde_json::Map::new();
        files.insert(bundle_name.clone(), self.store(id, &bundle_name, &bundle_bytes, "application/json").await?);
        let report = serde_json::to_vec_pretty(&json!({ "summary": summary, "manifest": manifest })).unwrap_or_default();
        files.insert("report.json".into(), self.store(id, "report.json", &report, "application/json").await?);

        Ok(json!({ "summary": summary, "manifest": manifest, "files": files }))
    }

    async fn download(&self, url: &str) -> Result<(String, Vec<u8>)> {
        let fail = |message: String| {
            AppError::coded(StatusCode::BAD_GATEWAY, "FILE_URL_UNREACHABLE", message).with_details(json!({ "file_url": url }))
        };
        let mut res = self
            .http
            .get(url)
            .timeout(Duration::from_secs(self.config.file_url_timeout_seconds))
            .send()
            .await
            .map_err(|e| fail(format!("Could not download file_url: {}", e)))?;
        if !res.status().is_success() {
            return Err(fail(format!("file_url answered with HTTP {}", res.status().as_u16())).with_retryable(res.status().is_server_error()));
        }
        let name = res
            .url()
            .path_segments()
            .and_then(|mut s| s.next_back())
            .filter(|s| !s.is_empty())
            .unwrap_or("file")
            .to_string();
        let limit = self.config.max_upload_bytes;
        let mut bytes = Vec::new();
        while let Some(chunk) = res.chunk().await.map_err(|e| fail(format!("Download interrupted: {}", e)))? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > limit {
                return Err(AppError::coded(StatusCode::PAYLOAD_TOO_LARGE, "FILE_TOO_LARGE", format!("The file is larger than {} bytes", limit))
                    .with_retryable(false));
            }
        }
        Ok((name, bytes))
    }

    async fn store(&self, id: &str, name: &str, bytes: &[u8], content_type: &str) -> Result<Value> {
        let key = format!("jobs/{}/{}", id, safe_file_name(name));
        self.storage.put(&key, bytes).await?;
        Ok(serde_json::to_value(StoredFile {
            key,
            size_bytes: bytes.len() as u64,
            content_type: content_type.to_string(),
        })
        .unwrap_or_default())
    }
}

pub fn sign_callback(secret: &str, timestamp: &str, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

pub async fn current_crypto_mode(pool: &SqlitePool) -> String {
    sqlx::query_scalar::<_, String>("SELECT config_value FROM system_config WHERE config_key = 'crypto_mode'")
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "Hybrid".to_string())
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

// --------------------------------------------------------------- bench ops

const BENCH_OPS: &[&str] = &[
    "ml_kem_768_keygen",
    "ml_kem_768_encapsulate",
    "ml_kem_768_decapsulate",
    "ml_dsa_65_keygen",
    "ml_dsa_65_sign",
    "ml_dsa_65_verify",
    "hybrid_keygen",
    "hybrid_encapsulate",
    "hybrid_sign",
    "hybrid_verify",
    "aes_256_gcm_encrypt",
    "aes_256_gcm_decrypt",
];

#[derive(Debug, Serialize)]
struct OpStats {
    operation: String,
    iterations: u32,
    avg_us: f64,
    median_us: f64,
    min_us: f64,
    max_us: f64,
    stddev_us: f64,
    #[serde(skip)]
    total_ms: f64,
}

fn time_loop(iterations: u32, mut f: impl FnMut() -> Result<()>) -> Result<Vec<f64>> {
    let mut samples = Vec::with_capacity(iterations as usize);
    for _ in 0..iterations {
        let t = Instant::now();
        f()?;
        samples.push(t.elapsed().as_secs_f64() * 1e6);
    }
    Ok(samples)
}

fn run_op(op: &str, iterations: u32, payload: &[u8]) -> Result<OpStats> {
    let kem = MLKEM::new(mlkem::MLKEM_768)?;
    let dsa = MLDSA::new(mldsa::MLDSA_65)?;
    let hybrid = HybridCrypto::new()?;
    let samples = match op {
        "ml_kem_768_keygen" => time_loop(iterations, || kem.generate_keypair().map(|_| ()))?,
        "ml_kem_768_encapsulate" => {
            let kp = kem.generate_keypair()?;
            time_loop(iterations, || kem.encapsulate(&kp.public_key).map(|_| ()))?
        }
        "ml_kem_768_decapsulate" => {
            let kp = kem.generate_keypair()?;
            let enc = kem.encapsulate(&kp.public_key)?;
            time_loop(iterations, || kem.decapsulate(&enc.ciphertext, &kp.secret_key).map(|_| ()))?
        }
        "ml_dsa_65_keygen" => time_loop(iterations, || dsa.generate_keypair().map(|_| ()))?,
        "ml_dsa_65_sign" => {
            let kp = dsa.generate_keypair()?;
            time_loop(iterations, || dsa.sign(payload, &kp.secret_key).map(|_| ()))?
        }
        "ml_dsa_65_verify" => {
            let kp = dsa.generate_keypair()?;
            let sig = dsa.sign(payload, &kp.secret_key)?;
            time_loop(iterations, || match dsa.verify(payload, &sig.signature, &kp.public_key)? {
                true => Ok(()),
                false => Err(AppError::Crypto("ML-DSA verify failed during benchmark".into())),
            })?
        }
        "hybrid_keygen" => time_loop(iterations, || hybrid.generate_hybrid_keypair().map(|_| ()))?,
        "hybrid_encapsulate" => {
            let (pk, _) = hybrid.generate_hybrid_keypair()?;
            time_loop(iterations, || hybrid.encapsulate(&pk).map(|_| ()))?
        }
        "hybrid_sign" => {
            let (_, sk) = hybrid.generate_hybrid_keypair()?;
            time_loop(iterations, || hybrid.hybrid_sign(payload, &sk).map(|_| ()))?
        }
        "hybrid_verify" => {
            let (pk, sk) = hybrid.generate_hybrid_keypair()?;
            let (a, b) = hybrid.hybrid_sign(payload, &sk)?;
            time_loop(iterations, || hybrid.hybrid_verify(payload, &a, &b, &pk).map(|_| ()))?
        }
        "aes_256_gcm_encrypt" => {
            let key = [7u8; 32];
            time_loop(iterations, || utils::encrypt_aes_gcm(payload, &key).map(|_| ()))?
        }
        "aes_256_gcm_decrypt" => {
            let key = [7u8; 32];
            let (ct, nonce) = utils::encrypt_aes_gcm(payload, &key)?;
            time_loop(iterations, || utils::decrypt_aes_gcm(&ct, &key, &nonce).map(|_| ()))?
        }
        other => return Err(AppError::Validation(format!("Unknown benchmark operation {}", other))),
    };

    let mut sorted = samples.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len() as f64;
    let total: f64 = sorted.iter().sum();
    let avg = total / n;
    let median = if sorted.len() % 2 == 0 {
        (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
    } else {
        sorted[sorted.len() / 2]
    };
    let var = sorted.iter().map(|s| (s - avg).powi(2)).sum::<f64>() / n;
    Ok(OpStats {
        operation: op.to_string(),
        iterations,
        avg_us: avg,
        median_us: median,
        min_us: sorted[0],
        max_us: sorted[sorted.len() - 1],
        stddev_us: var.sqrt(),
        total_ms: total / 1000.0,
    })
}
