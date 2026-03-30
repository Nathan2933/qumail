use actix_web::{web, HttpResponse, Responder};
use serde::Serialize;
use crate::crypto::HybridCrypto;
use crate::error::Result;

#[derive(Serialize)]
struct SecurityStatusResponse {
    mlkem_status: String,
    mldsa_status: String,
    hybrid_mode: bool,
    protection_level: String,
    quantum_threat_level: String,
    estimated_safe_years: u32,
}

#[derive(Serialize)]
struct DemoKeysResponse {
    pqc_key: String,
    classical_key: String,
}

async fn get_security_status() -> Result<impl Responder> {
    let hybrid = HybridCrypto::new()?;
    let status = hybrid.get_security_status();

    Ok(HttpResponse::Ok().json(SecurityStatusResponse {
        mlkem_status: if status.mlkem_healthy { "healthy".to_string() } else { "degraded".to_string() },
        mldsa_status: if status.mldsa_healthy { "healthy".to_string() } else { "degraded".to_string() },
        hybrid_mode: status.hybrid_mode,
        protection_level: status.protection_level,
        quantum_threat_level: "low".to_string(),
        estimated_safe_years: 15,
    }))
}

async fn get_demo_keys() -> Result<impl Responder> {
    // Generate actual hybrid keys using the backend cryptographic engine
    let hybrid = HybridCrypto::new()?;
    let (public_key, _secret_key) = hybrid.generate_hybrid_keypair()?;
    
    // Convert keys to hex to send to frontend
    let pqc_hex = hex::encode(&public_key.pqc_kem);
    let classical_hex = hex::encode(&public_key.classical_kem);
    
    Ok(HttpResponse::Ok().json(DemoKeysResponse {
        pqc_key: pqc_hex,
        classical_key: classical_hex,
    }))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/security")
            .route("/status", web::get().to(get_security_status))
            .route("/demo-keys", web::get().to(get_demo_keys))
    );
}










