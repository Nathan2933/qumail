/*!
 * ML-DSA (Module-Lattice-Based Digital Signature Algorithm)
 *
 * Dilithium3 via `pqc_dilithium`. Sign uses the stored secret key bytes;
 * verify uses `pqc_dilithium::verify` against the stored public key.
 */

use crate::error::{AppError, Result};
use pqc_dilithium::{verify as dilithium_verify, Keypair, SECRETKEYBYTES};
use tracing::{debug, info};

pub const MLDSA_65: &str = "Dilithium3";

#[derive(Debug, Clone)]
pub struct SigningKeyPair {
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Signature {
    pub signature: Vec<u8>,
}

pub struct MLDSA {
    _algorithm: String,
}

impl MLDSA {
    pub fn new(algorithm: &str) -> Result<Self> {
        Ok(Self {
            _algorithm: algorithm.to_string(),
        })
    }

    pub fn generate_keypair(&self) -> Result<SigningKeyPair> {
        let keys = Keypair::generate();
        let public_key = keys.public.to_vec();
        let secret_key = keys.expose_secret().to_vec();

        debug!(
            "ML-DSA (Dilithium3) keypair generated - PK: {} bytes, SK: {} bytes",
            public_key.len(),
            secret_key.len()
        );

        Ok(SigningKeyPair {
            public_key,
            secret_key,
        })
    }

    pub fn sign(&self, message: &[u8], secret_key: &[u8]) -> Result<Signature> {
        let keys = keypair_with_secret(secret_key)?;
        let sig = keys.sign(message);

        debug!("ML-DSA signature created - {} bytes", sig.len());

        Ok(Signature {
            signature: sig.to_vec(),
        })
    }

    pub fn verify(&self, message: &[u8], signature: &[u8], public_key: &[u8]) -> Result<bool> {
        match dilithium_verify(signature, message, public_key) {
            Ok(()) => {
                debug!("ML-DSA signature verification: SUCCESS");
                Ok(true)
            }
            Err(_) => {
                debug!("ML-DSA signature verification: FAILED");
                Ok(false)
            }
        }
    }
}

/// `pqc_dilithium::Keypair` does not expose a from-bytes constructor.
/// Copy the stored secret into a generated keypair at the live field offset.
fn keypair_with_secret(secret_key: &[u8]) -> Result<Keypair> {
    if secret_key.len() != SECRETKEYBYTES {
        return Err(AppError::Crypto(format!(
            "Invalid Dilithium secret key length: expected {}, got {}",
            SECRETKEYBYTES,
            secret_key.len()
        )));
    }

    let mut keys = Keypair::generate();
    let offset = {
        let base = &keys as *const Keypair as usize;
        let secret_ptr = keys.expose_secret().as_ptr() as usize;
        secret_ptr.checked_sub(base).ok_or_else(|| {
            AppError::Crypto("Dilithium secret key pointer was before struct base".to_string())
        })?
    };

    unsafe {
        let dest = (&mut keys as *mut Keypair as *mut u8).add(offset);
        std::ptr::copy_nonoverlapping(secret_key.as_ptr(), dest, SECRETKEYBYTES);
    }

    Ok(keys)
}

pub fn test_availability() {
    info!("ML-DSA (Dilithium3) lattice signatures - pqc_dilithium");
}
