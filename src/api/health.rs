use actix_web::{web, HttpResponse, Responder};
use serde::Serialize;
use serde_json::json;

use crate::AppState;

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    version: String,
    pqc_enabled: bool,
}

/// Liveness: the process is up and answering.
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        pqc_enabled: true,
    })
}

/// Readiness: the database answers, storage is writable and the crypto
/// primitives work. Returns 503 with the failing checks otherwise.
async fn ready(state: web::Data<AppState>) -> impl Responder {
    let database = match sqlx::query_scalar::<_, i64>("SELECT 1").fetch_one(&state.pool).await {
        Ok(_) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    };
    let storage = match state.storage.check_writable().await {
        Ok(_) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    };
    let crypto = match web::block(crypto_self_test).await {
        Ok(Ok(())) => json!({ "ok": true }),
        Ok(Err(e)) => json!({ "ok": false, "error": e }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    };
    let all_ok = [&database, &storage, &crypto].iter().all(|c| c["ok"] == json!(true));
    let body = json!({
        "status": if all_ok { "ready" } else { "not_ready" },
        "checks": { "database": database, "storage": storage, "crypto": crypto },
    });
    if all_ok {
        HttpResponse::Ok().json(body)
    } else {
        HttpResponse::ServiceUnavailable().json(body)
    }
}

/// ML-KEM round trip plus an ML-DSA sign/verify.
fn crypto_self_test() -> Result<(), String> {
    use crate::crypto::{mldsa, mlkem, MLDSA, MLKEM};
    let kem = MLKEM::new(mlkem::MLKEM_768).map_err(|e| e.to_string())?;
    let kp = kem.generate_keypair().map_err(|e| e.to_string())?;
    let enc = kem.encapsulate(&kp.public_key).map_err(|e| e.to_string())?;
    let ss = kem.decapsulate(&enc.ciphertext, &kp.secret_key).map_err(|e| e.to_string())?;
    if ss != enc.shared_secret {
        return Err("ML-KEM round trip mismatch".into());
    }
    let dsa = MLDSA::new(mldsa::MLDSA_65).map_err(|e| e.to_string())?;
    let kp = dsa.generate_keypair().map_err(|e| e.to_string())?;
    let sig = dsa.sign(b"ready", &kp.secret_key).map_err(|e| e.to_string())?;
    if !dsa.verify(b"ready", &sig.signature, &kp.public_key).map_err(|e| e.to_string())? {
        return Err("ML-DSA verify failed".into());
    }
    Ok(())
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_check))
        .route("/ready", web::get().to(ready));
}
