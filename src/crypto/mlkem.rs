    /*!
 * ML-KEM (Module-Lattice-Based Key Encapsulation Mechanism)
 * 
 * ✅ REAL LATTICE-BASED CRYPTOGRAPHY using pqc_kyber
 * This is ACTUAL quantum-safe encryption using Module-LWE
 */

use crate::error::{AppError, Result};
use pqc_kyber::{keypair, encapsulate, decapsulate, PublicKey};
use tracing::{info, debug};

// Kyber768 constants
const PUBLIC_KEY_BYTES: usize = 1184;
const SECRET_KEY_BYTES: usize = 2400;
const CIPHERTEXT_BYTES: usize = 1088;

pub const MLKEM_768: &str = "Kyber768";

#[derive(Debug, Clone)]
pub struct KeyPair {
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Encapsulation {
    pub ciphertext: Vec<u8>,
    pub shared_secret: Vec<u8>,
}

pub struct MLKEM {
    _algorithm: String,
}

impl MLKEM {
    pub fn new(algorithm: &str) -> Result<Self> {
        Ok(Self {
            _algorithm: algorithm.to_string(),
        })
    }

    /// Generate ML-KEM-768 keypair using REAL lattice cryptography
    pub fn generate_keypair(&self) -> Result<KeyPair> {
        // Generate REAL Kyber768 keypair using lattice-based cryptography
        let mut rng = rand::thread_rng();
        let keys = keypair(&mut rng)
            .map_err(|e| AppError::Crypto(format!("Kyber keypair generation failed: {:?}", e)))?;
        
        let public_key = keys.public.to_vec();
        let secret_key = keys.secret.to_vec();

        debug!(
            "✅ REAL ML-KEM-768 keypair generated - PK: {} bytes, SK: {} bytes",
            public_key.len(),
            secret_key.len()
        );

        Ok(KeyPair {
            public_key,
            secret_key,
        })
    }

    /// Encapsulate using REAL lattice-based ML-KEM
    pub fn encapsulate(&self, public_key: &[u8]) -> Result<Encapsulation> {
        // Convert to Kyber public key
        let pk = PublicKey::try_from(public_key)
            .map_err(|e| AppError::Crypto(format!("Invalid public key: {:?}", e)))?;
        
        // REAL lattice-based encapsulation
        let mut rng = rand::thread_rng();
        let (ciphertext, shared_secret) = encapsulate(&pk, &mut rng)
            .map_err(|e| AppError::Crypto(format!("Kyber encapsulation failed: {:?}", e)))?;

        debug!(
            "✅ REAL ML-KEM-768 encapsulation - CT: {} bytes, Secret: {} bytes (lattice-based)",
            ciphertext.len(),
            shared_secret.len()
        );

        Ok(Encapsulation {
            ciphertext: ciphertext.to_vec(),
            shared_secret: shared_secret.to_vec(),
        })
    }

    /// Decapsulate using REAL lattice-based ML-KEM
    pub fn decapsulate(&self, ciphertext_bytes: &[u8], secret_key_bytes: &[u8]) -> Result<Vec<u8>> {
        // Validate lengths
        if secret_key_bytes.len() != SECRET_KEY_BYTES {
            return Err(AppError::Crypto(format!(
                "Invalid secret key length: expected {}, got {}",
                SECRET_KEY_BYTES, secret_key_bytes.len()
            )));
        }
        
        if ciphertext_bytes.len() != CIPHERTEXT_BYTES {
            return Err(AppError::Crypto(format!(
                "Invalid ciphertext length: expected {}, got {}",
                CIPHERTEXT_BYTES, ciphertext_bytes.len()
            )));
        }
        
        // REAL lattice-based decapsulation
        let shared_secret = decapsulate(ciphertext_bytes, secret_key_bytes)
            .map_err(|e| AppError::Crypto(format!("Kyber decapsulation failed: {:?}", e)))?;

        debug!(
            "✅ REAL ML-KEM-768 decapsulation successful - {} bytes (lattice-based)",
            shared_secret.len()
        );

        Ok(shared_secret.to_vec())
    }
}

pub fn test_availability() {
    info!("✅ ML-KEM-768 (REAL Lattice-Based) is available - pqc_kyber");
}
