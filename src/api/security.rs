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

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/security")
            .route("/status", web::get().to(get_security_status))
    );
}





