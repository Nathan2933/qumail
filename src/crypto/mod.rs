pub mod mlkem;
pub mod mldsa;
pub mod hybrid;
pub mod timelock;
pub mod utils;
pub mod classical;

pub use mlkem::MLKEM;
pub use mldsa::MLDSA;
pub use hybrid::{HybridCrypto, HybridPublicKey, HybridSecretKey, HybridEncapsulation, SecurityStatus};
pub use timelock::TimeLock;
pub use utils::{encrypt_aes_gcm, decrypt_aes_gcm};
pub use classical::ClassicalCrypto;

/// Crypto mode configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoMode {
    PostQuantum,  // ML-KEM + ML-DSA (quantum-safe)
    Classical,    // RSA + DSA (traditional)
    Hybrid,       // Both combined (maximum security)
}




