//! HTTP tests against a real QuMail server on a random local port, one per
//! point of the service checklist (p2 = documented API, p3 = jobs, ...).

use std::net::TcpListener;
use std::time::Duration;

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use qumail::config::Config;
use qumail::{build_app, AppState};
use serde_json::{json, Value};
use tempfile::TempDir;
use tokio::sync::mpsc;

struct TestServer {
    base: String,
    config: Config,
    client: reqwest::Client,
    _dir: TempDir,
}

async fn start() -> TestServer {
    let dir = tempfile::tempdir().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let base = format!("http://127.0.0.1:{}", port);

    let mut config = Config::from_env().unwrap();
    config.port = port;
    config.public_base_url = base.clone();
    config.database_url = format!("sqlite://{}", dir.path().join("test.db").display()).replace('\\', "/");
    config.storage_dir = dir.path().join("storage");
    config.benchmark_csv_path = dir.path().join("missing.csv");
    config.callback_max_attempts = 2;

    let state = AppState::init(config.clone()).await.unwrap();
    let server = HttpServer::new(move || build_app(state.clone()))
        .workers(2)
        .listen(listener)
        .unwrap()
        .run();
    actix_web::rt::spawn(server);

    TestServer { base, config, client: reqwest::Client::new(), _dir: dir }
}

impl TestServer {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn get(&self, path: &str) -> (u16, Value) {
        let res = self.client.get(self.url(path)).send().await.unwrap();
        let status = res.status().as_u16();
        (status, res.json().await.unwrap_or(Value::Null))
    }

    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let res = self.client.post(self.url(path)).json(&body).send().await.unwrap();
        let status = res.status().as_u16();
        (status, res.json().await.unwrap_or(Value::Null))
    }

    async fn register(&self, name: &str) -> Value {
        let (status, body) = self
            .post(
                "/api/v1/auth/register",
                json!({ "username": name, "email": format!("{}@example.test", name), "password": "pw" }),
            )
            .await;
        assert_eq!(status, 201, "{}", body);
        body
    }

    async fn wait_for_job(&self, id: &str) -> Value {
        for _ in 0..600 {
            let (_, job) = self.get(&format!("/api/v1/jobs/{}", id)).await;
            if job["status"] == "succeeded" || job["status"] == "failed" {
                return job;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("job {} did not finish", id);
    }
}

fn assert_error_shape(body: &Value, code: &str) {
    let err = &body["error"];
    assert_eq!(err["code"], code, "{}", body);
    let c = err["code"].as_str().unwrap();
    assert!(c.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_'), "{}", c);
    assert!(err["message"].is_string(), "{}", body);
    assert!(err["retryable"].is_boolean(), "{}", body);
    assert!(err["details"].is_object(), "{}", body);
    assert_eq!(body.as_object().unwrap().len(), 1, "only an `error` key: {}", body);
}

/// A small HTTP server that records callbacks and serves a file for `file_url`.
async fn start_helper() -> (String, mpsc::UnboundedReceiver<(Value, String, String)>) {
    let (tx, rx) = mpsc::unbounded_channel::<(Value, String, String)>();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let server = HttpServer::new(move || {
        let tx = tx.clone();
        App::new()
            .route(
                "/callback",
                web::post().to(move |req: HttpRequest, body: web::Bytes| {
                    let tx = tx.clone();
                    async move {
                        let header = |n: &str| {
                            req.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_string()
                        };
                        let raw = String::from_utf8_lossy(&body).to_string();
                        let _ = tx.send((
                            serde_json::from_slice(&body).unwrap_or(Value::Null),
                            format!("{}|{}", header("x-qumail-timestamp"), header("x-qumail-signature")),
                            raw,
                        ));
                        HttpResponse::Ok().finish()
                    }
                }),
            )
            .route("/files/report.txt", web::get().to(|| async { HttpResponse::Ok().body("quarterly numbers") }))
    })
    .workers(1)
    .listen(listener)
    .unwrap()
    .run();
    actix_web::rt::spawn(server);
    (base, rx)
}

#[actix_web::test]
async fn p2_openapi_matches_the_running_service() {
    let srv = start().await;
    let on_disk: Value = serde_json::from_str(include_str!("../openapi.json")).unwrap();
    let (status, served) = srv.get("/api/v1/openapi.json").await;
    assert_eq!(status, 200);
    assert_eq!(served, on_disk, "the served document must be the file in the repo");
    assert_eq!(on_disk["openapi"], "3.1.0");

    // Every documented operation is routed (no ROUTE_NOT_FOUND / METHOD_NOT_ALLOWED).
    let mut checked = 0;
    for (path, ops) in on_disk["paths"].as_object().unwrap() {
        let concrete = path.replace("{user_id}", "u1").replace("{id}", "j1").replace("{key}", "jobs/x/y.csv");
        for method in ops.as_object().unwrap().keys() {
            let req = match method.as_str() {
                "get" => srv.client.get(srv.url(&concrete)),
                "post" => srv.client.post(srv.url(&concrete)).json(&json!({})),
                other => panic!("unexpected method {}", other),
            };
            let res = req.send().await.unwrap();
            let status = res.status().as_u16();
            let body: Value = res.json().await.unwrap_or(Value::Null);
            let code = body.pointer("/error/code").and_then(|c| c.as_str()).unwrap_or("");
            assert!(
                code != "ROUTE_NOT_FOUND" && code != "METHOD_NOT_ALLOWED" && status != 405,
                "{} {} is documented but not routed ({} {})",
                method,
                path,
                status,
                body
            );
            checked += 1;
        }
    }
    assert!(checked >= 20);

    // And everything is under /api/v1: the old /api prefix is gone.
    let (status, body) = srv.get("/api/users").await;
    assert_eq!(status, 404);
    assert_error_shape(&body, "ROUTE_NOT_FOUND");
}

#[actix_web::test]
async fn p3_jobs_progress_links_and_signed_callback() {
    let srv = start().await;
    let (helper, mut callbacks) = start_helper().await;

    let res = srv
        .client
        .post(srv.url("/api/v1/jobs/benchmark"))
        .json(&json!({ "iterations": 2, "payload_bytes": 256, "seed": 7, "callback_url": format!("{}/callback", helper) }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 202);
    let location = res.headers().get("location").unwrap().to_str().unwrap().to_string();
    let accepted: Value = res.json().await.unwrap();
    let id = accepted["job_id"].as_str().unwrap().to_string();
    assert_eq!(accepted["status"], "queued");
    assert!(location.ends_with(&format!("/api/v1/jobs/{}", id)));

    let job = srv.wait_for_job(&id).await;
    assert_eq!(job["status"], "succeeded", "{}", job);
    assert_eq!(job["progress"], 100);
    assert_eq!(job["kind"], "benchmark");
    assert!(job["started_at"].is_string() && job["finished_at"].is_string());
    assert_eq!(job["result"]["summary"]["operations"].as_array().unwrap().len(), 12);

    // Result files come back as signed links that work...
    let csv_url = job["links"]["files"]["results.csv"].as_str().unwrap();
    let res = srv.client.get(csv_url).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 200);
    assert!(res.text().await.unwrap().starts_with("operation,iterations"));
    // ...and stop working when tampered with.
    let tampered = format!("{}0", csv_url);
    let res = srv.client.get(tampered).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 403);
    assert_error_shape(&res.json().await.unwrap(), "INVALID_LINK_SIGNATURE");

    // The callback arrives signed with HMAC-SHA256 over "{timestamp}.{body}".
    let (body, sig_headers, raw) = tokio::time::timeout(Duration::from_secs(10), callbacks.recv())
        .await
        .expect("callback within 10s")
        .unwrap();
    assert_eq!(body["job_id"], id);
    assert_eq!(body["status"], "succeeded");
    let (timestamp, signature) = sig_headers.split_once('|').unwrap();
    let expected = qumail::jobs::sign_callback(&srv.config.callback_signing_secret, timestamp, raw.as_bytes());
    assert_eq!(signature, format!("sha256={}", expected));
}

#[actix_web::test]
async fn p4_idempotency_key() {
    let srv = start().await;
    let body = json!({ "username": "ida", "email": "ida@example.test", "password": "pw" });
    let send = |key: &'static str, body: Value| {
        srv.client.post(srv.url("/api/v1/auth/register")).header("Idempotency-Key", key).json(&body).send()
    };

    let first = send("k-1", body.clone()).await.unwrap();
    assert_eq!(first.status().as_u16(), 201);
    assert_eq!(first.headers()["idempotent-replayed"], "false");
    let first_body: Value = first.json().await.unwrap();

    let again = send("k-1", body.clone()).await.unwrap();
    assert_eq!(again.status().as_u16(), 201);
    assert_eq!(again.headers()["idempotent-replayed"], "true");
    assert_eq!(again.json::<Value>().await.unwrap(), first_body, "stored response is replayed as-is");

    let (_, users) = srv.get("/api/v1/users").await;
    assert_eq!(users.as_array().unwrap().len(), 1, "the work ran once");

    let other = send("k-1", json!({ "username": "eve", "email": "eve@example.test", "password": "pw" })).await.unwrap();
    assert_eq!(other.status().as_u16(), 409);
    let other: Value = other.json().await.unwrap();
    assert_error_shape(&other, "IDEMPOTENCY_KEY_REUSED");
    assert_eq!(other["error"]["retryable"], false);

    // Jobs too: the same key gives back the same job, not a second one.
    let job = |key: &'static str| {
        srv.client
            .post(srv.url("/api/v1/jobs/benchmark"))
            .header("Idempotency-Key", key)
            .json(&json!({ "iterations": 1 }))
            .send()
    };
    let a: Value = job("job-1").await.unwrap().json().await.unwrap();
    let b = job("job-1").await.unwrap();
    assert_eq!(b.status().as_u16(), 202);
    let b: Value = b.json().await.unwrap();
    assert_eq!(a["job_id"], b["job_id"]);

    // Uploads replay too, even though the multipart boundary changes per send.
    srv.register("rcpt").await;
    let upload = || {
        let form = reqwest::multipart::Form::new()
            .text("recipient_email", "rcpt@example.test")
            .part("file", reqwest::multipart::Part::bytes(b"abc".to_vec()).file_name("a.txt"));
        srv.client.post(srv.url("/api/v1/jobs/encrypt-file")).header("Idempotency-Key", "up-1").multipart(form).send()
    };
    let a: Value = upload().await.unwrap().json().await.unwrap();
    let b = upload().await.unwrap();
    assert_eq!(b.headers()["idempotent-replayed"], "true");
    assert_eq!(b.json::<Value>().await.unwrap()["job_id"], a["job_id"]);
}

#[actix_web::test]
async fn p5_errors_have_one_shape() {
    let srv = start().await;
    srv.register("errs").await;

    let (s, b) = srv.get("/api/v1/does-not-exist").await;
    assert_eq!(s, 404);
    assert_error_shape(&b, "ROUTE_NOT_FOUND");

    // actix answers a wrong method on a known path with 404; it still has the shape.
    let res = srv.client.delete(srv.url("/api/v1/messages")).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 404);
    let b: Value = res.json().await.unwrap();
    assert_error_shape(&b, "ROUTE_NOT_FOUND");
    assert_eq!(b["error"]["details"]["method"], "DELETE");

    let res = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .header("content-type", "application/json")
        .body("{not json")
        .send()
        .await
        .unwrap();
    assert_eq!(res.status().as_u16(), 400);
    assert_error_shape(&res.json().await.unwrap(), "INVALID_JSON");

    let (s, b) = srv.post("/api/v1/auth/login", json!({ "email": "errs@example.test", "password": "wrong" })).await;
    assert_eq!(s, 401);
    assert_error_shape(&b, "UNAUTHORIZED");

    let (s, b) = srv.post("/api/v1/auth/register", json!({ "username": "errs", "email": "errs@example.test", "password": "pw" })).await;
    assert_eq!(s, 409);
    assert_error_shape(&b, "ALREADY_EXISTS");

    let (s, b) = srv
        .post("/api/v1/messages", json!({ "sender_email": "errs@example.test", "recipient_email": "ghost@example.test", "message": "hi" }))
        .await;
    assert_eq!(s, 404);
    assert_error_shape(&b, "RECIPIENT_NOT_FOUND");

    let (s, b) = srv.post("/api/v1/jobs/benchmark", json!({ "iterations": 0 })).await;
    assert_eq!(s, 400);
    assert_error_shape(&b, "INVALID_ITERATIONS");

    let (s, b) = srv.post("/api/v1/jobs/benchmark", json!({ "callback_url": "ftp://x" })).await;
    assert_eq!(s, 400);
    assert_error_shape(&b, "INVALID_CALLBACK_URL");

    let (s, b) = srv.get("/api/v1/jobs/nope").await;
    assert_eq!(s, 404);
    assert_error_shape(&b, "JOB_NOT_FOUND");

    let res = srv.client.post(srv.url("/api/v1/jobs/encrypt-file")).body("x").send().await.unwrap();
    assert_eq!(res.status().as_u16(), 415);
    assert_error_shape(&res.json().await.unwrap(), "UNSUPPORTED_MEDIA_TYPE");

    let (s, b) = srv.get("/api/v1/benchmarks").await;
    assert_eq!(s, 404);
    assert_error_shape(&b, "BENCHMARKS_NOT_FOUND");

    let res = srv.client.post(srv.url("/api/v1/auth/login")).header("Idempotency-Key", "bad key with spaces").json(&json!({})).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 400);
    assert_error_shape(&res.json().await.unwrap(), "INVALID_IDEMPOTENCY_KEY");
}

#[actix_web::test]
async fn p7_file_in_encrypted_file_out_as_a_link() {
    let srv = start().await;
    let (helper, _callbacks) = start_helper().await;
    srv.register("sender").await;
    srv.register("receiver").await;

    // Upload as multipart.
    let form = reqwest::multipart::Form::new()
        .text("recipient_email", "receiver@example.test")
        .text("sender_email", "sender@example.test")
        .part("file", reqwest::multipart::Part::bytes(b"top secret plans".to_vec()).file_name("plans.txt"));
    let res = srv.client.post(srv.url("/api/v1/jobs/encrypt-file")).multipart(form).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 202);
    let id = res.json::<Value>().await.unwrap()["job_id"].as_str().unwrap().to_string();
    let job = srv.wait_for_job(&id).await;
    assert_eq!(job["status"], "succeeded", "{}", job);
    assert_eq!(job["result"]["summary"]["signed"], true);
    assert_eq!(job["result"]["summary"]["signature_ok"], true);
    assert_eq!(job["result"]["summary"]["plaintext_bytes"], 16);
    let bundle_url = job["links"]["files"]["plans.txt.qumail.json"].as_str().unwrap();
    let bundle: Value = srv.client.get(bundle_url).send().await.unwrap().json().await.unwrap();
    assert_eq!(bundle["format"], "qumail-encrypted-file-v1");
    assert_eq!(bundle["file_name"], "plans.txt");
    assert!(!bundle["ciphertext"].as_str().unwrap().contains("top secret"));

    // Or give a URL.
    let (s, accepted) = srv
        .post(
            "/api/v1/jobs/encrypt-file",
            json!({ "recipient_email": "receiver@example.test", "file_url": format!("{}/files/report.txt", helper) }),
        )
        .await;
    assert_eq!(s, 202, "{}", accepted);
    let job = srv.wait_for_job(accepted["job_id"].as_str().unwrap()).await;
    assert_eq!(job["status"], "succeeded", "{}", job);
    assert_eq!(job["result"]["summary"]["file_name"], "report.txt");
    assert_eq!(job["result"]["summary"]["signed"], false);
    assert!(job["links"]["files"]["report.txt.qumail.json"].is_string());

    // A URL that does not answer fails the job with a clear, retryable code.
    let (_, accepted) = srv
        .post("/api/v1/jobs/encrypt-file", json!({ "recipient_email": "receiver@example.test", "file_url": format!("{}/missing", helper) }))
        .await;
    let job = srv.wait_for_job(accepted["job_id"].as_str().unwrap()).await;
    assert_eq!(job["status"], "failed");
    assert_eq!(job["error"]["code"], "FILE_URL_UNREACHABLE");

    // Uploads over MAX_UPLOAD_BYTES are refused.
    let big = vec![b'x'; srv.config.max_upload_bytes + 1];
    let form = reqwest::multipart::Form::new()
        .text("recipient_email", "receiver@example.test")
        .part("file", reqwest::multipart::Part::bytes(big).file_name("big.bin"));
    let res = srv.client.post(srv.url("/api/v1/jobs/encrypt-file")).multipart(form).send().await.unwrap();
    assert_eq!(res.status().as_u16(), 413);
}

#[actix_web::test]
async fn p8_correlation_id_health_ready() {
    let srv = start().await;

    let res = srv.client.get(srv.url("/health")).header("X-Correlation-Id", "trace-abc-123").send().await.unwrap();
    assert_eq!(res.status().as_u16(), 200);
    assert_eq!(res.headers()["x-correlation-id"], "trace-abc-123");

    let res = srv.client.get(srv.url("/api/v1/users")).send().await.unwrap();
    let generated = res.headers()["x-correlation-id"].to_str().unwrap().to_string();
    assert_eq!(generated.len(), 36, "a UUID is generated when none is sent");

    let (s, ready) = srv.get("/ready").await;
    assert_eq!(s, 200, "{}", ready);
    assert_eq!(ready["status"], "ready");
    for check in ["database", "storage", "crypto"] {
        assert_eq!(ready["checks"][check]["ok"], true, "{}", ready);
    }

    // Jobs carry the correlation id of the request that started them.
    let res = srv
        .client
        .post(srv.url("/api/v1/jobs/benchmark"))
        .header("X-Correlation-Id", "trace-job-1")
        .json(&json!({ "iterations": 1 }))
        .send()
        .await
        .unwrap();
    let id = res.json::<Value>().await.unwrap()["job_id"].as_str().unwrap().to_string();
    let job = srv.wait_for_job(&id).await;
    assert_eq!(job["correlation_id"], "trace-job-1");
}

#[actix_web::test]
async fn p9_manifest_on_messages_and_jobs() {
    let srv = start().await;
    srv.register("mia").await;
    srv.register("noah").await;

    let (s, msg) = srv
        .post("/api/v1/messages", json!({ "sender_email": "mia@example.test", "recipient_email": "noah@example.test", "message": "hi noah" }))
        .await;
    assert_eq!(s, 201, "{}", msg);
    let m = &msg["manifest"];
    assert_eq!(m["engine"]["name"], "qumail");
    assert_eq!(m["engine"]["version"], env!("CARGO_PKG_VERSION"));
    let providers = m["providers"].as_array().unwrap();
    let kyber = providers.iter().find(|p| p["library"] == "pqc_kyber").unwrap();
    assert!(kyber["version"].as_str().unwrap().starts_with("0.7"), "{}", kyber);
    assert!(providers.iter().any(|p| p["library"] == "pqc_dilithium"));
    for t in ["hybrid_encapsulate", "aes_gcm_encrypt", "hybrid_sign"] {
        assert!(m["timings_ms"][t].is_number(), "{}", m);
    }
    assert!(m["cost_estimate"]["cpu_ms"].is_number());
    assert!(!m["warnings"].as_array().unwrap().is_empty());
    assert!(m["licenses"]["ring"].is_string());

    let (_, accepted) = srv.post("/api/v1/jobs/benchmark", json!({ "iterations": 1, "seed": 1234 })).await;
    let job = srv.wait_for_job(accepted["job_id"].as_str().unwrap()).await;
    let m = &job["result"]["manifest"];
    assert_eq!(m["seed"], 1234);
    assert_eq!(m["settings"]["iterations"], 1);
    assert!(m["timings_ms"]["ml_kem_768_keygen"].is_number());
}

#[actix_web::test]
async fn p10_batch_runner_writes_results() {
    let srv = start().await;
    let out = tempfile::tempdir().unwrap();
    let scenarios = concat!(env!("CARGO_MANIFEST_DIR"), "/scenarios");

    let mut opts = qumail::batch::BatchOptions::new(srv.base.clone(), out.path());
    opts.run_id = Some("p10".into());
    let summary = qumail::batch::run(std::path::Path::new(scenarios), &opts).await.unwrap();
    let report = failed_steps(out.path());
    assert_eq!(summary.failed, 0, "{}", report);
    assert!(summary.passed >= 5);

    let bench: Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("02_benchmark_job/result.json")).unwrap()).unwrap();
    let files = bench["steps"][0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    for f in files {
        assert!(out.path().join("02_benchmark_job").join(f.as_str().unwrap()).exists());
    }

    // Running the same batch again with the same run id replays every POST.
    let again = qumail::batch::run(std::path::Path::new(scenarios), &opts).await.unwrap();
    assert_eq!(again.failed, 0, "{}", failed_steps(out.path()));
    let first: Value =
        serde_json::from_str(&std::fs::read_to_string(out.path().join("01_register_and_message/result.json")).unwrap()).unwrap();
    assert_eq!(first["steps"][0]["replayed"], true);
}

/// The failing steps of a batch run, for assertion messages.
fn failed_steps(out: &std::path::Path) -> String {
    let mut report = String::new();
    for entry in std::fs::read_dir(out).unwrap().flatten() {
        let file = entry.path().join("result.json");
        if let Ok(raw) = std::fs::read_to_string(&file) {
            let result: Value = serde_json::from_str(&raw).unwrap();
            for step in result["steps"].as_array().unwrap() {
                if step["ok"] == false {
                    report.push_str(&format!("{} / {}: {}
", result["name"], step["name"], step));
                }
            }
        }
    }
    report
}

#[actix_web::test]
async fn p11_inspect_trace_and_tamper() {
    let srv = start().await;
    srv.register("ivy").await;
    srv.register("jon").await;
    let (_, msg) = srv
        .post("/api/v1/messages", json!({ "sender_email": "ivy@example.test", "recipient_email": "jon@example.test", "message": "inspect me" }))
        .await;
    let id = msg["id"].as_str().unwrap();

    let (s, trace) = srv.get(&format!("/api/v1/messages/{}/trace", id)).await;
    assert_eq!(s, 200, "{}", trace);
    let keys: Vec<&str> = trace["steps"].as_array().unwrap().iter().map(|s| s["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["plaintext", "ml_kem", "ecdh", "combine", "aes", "sign", "verify", "decrypt"]);
    assert_eq!(trace["checks"]["decrypt_ok"], true);
    assert_eq!(trace["checks"]["ml_dsa_ok"], true);
    assert_eq!(trace["checks"]["ecdsa_ok"], true);
    assert!(trace["steps"][1]["ms"].is_number(), "send-time timing is stored");
    assert!(trace["manifest"]["providers"].is_array());

    let tamper_path = format!("/api/v1/messages/{}/tamper", id);
    let tamper = |target: &'static str| srv.post(&tamper_path, json!({ "target": target }));
    let (s, t) = tamper("ciphertext").await;
    assert_eq!(s, 200, "{}", t);
    assert_eq!(t["original"]["decrypt_ok"], true);
    assert_eq!(t["tampered"]["decrypt_ok"], false);
    assert_eq!(t["tampered"]["ml_dsa_ok"], false);
    assert_eq!(t["tampered"]["ecdsa_ok"], false);
    assert_ne!(t["flipped"]["before"], t["flipped"]["after"]);

    let (_, t) = tamper("ml_dsa_signature").await;
    assert_eq!((t["tampered"]["ml_dsa_ok"].clone(), t["tampered"]["ecdsa_ok"].clone()), (json!(false), json!(true)));
    assert_eq!(t["tampered"]["protection_level"], "CLASSICAL ONLY");
    let (_, t) = tamper("ecdsa_signature").await;
    assert_eq!((t["tampered"]["ml_dsa_ok"].clone(), t["tampered"]["ecdsa_ok"].clone()), (json!(true), json!(false)));

    // The stored message is untouched.
    let (_, again) = srv.get(&format!("/api/v1/messages/{}/trace", id)).await;
    assert_eq!(again["checks"]["decrypt_ok"], true);
    assert_eq!(again["checks"]["ml_dsa_ok"], true);

    let (s, b) = tamper("nonsense").await;
    assert_eq!(s, 400);
    assert_error_shape(&b, "INVALID_TAMPER_TARGET");
    let (s, b) = srv.get("/api/v1/messages/nope/trace").await;
    assert_eq!(s, 404);
    assert_error_shape(&b, "MESSAGE_NOT_FOUND");

    let (s, report) = srv.get("/api/v1/admin/system-report").await;
    assert_eq!(s, 200);
    assert_eq!(report["counts"]["messages"], 1);
}
