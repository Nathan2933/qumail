use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct KeyPair {
    pub id: Uuid,
    pub user_id: Uuid,
    pub pqc_kem_public: Vec<u8>,
    pub pqc_kem_secret: Vec<u8>,
    pub classical_kem_public: Vec<u8>,
    pub classical_kem_secret: Vec<u8>,
    pub pqc_sig_public: Vec<u8>,
    pub pqc_sig_secret: Vec<u8>,
    pub classical_sig_public: Vec<u8>,
    pub classical_sig_secret: Vec<u8>,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct PublicKeyResponse {
    pub pqc_kem_public: String, // base64 encoded
    pub classical_kem_public: String,
    pub pqc_sig_public: String,
    pub classical_sig_public: String,
}










