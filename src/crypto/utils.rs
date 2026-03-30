/*!
 * Cryptographic utilities
 */

use ring::aead::{Aad, Nonce, LessSafeKey, UnboundKey, AES_256_GCM};
use ring::rand::{SystemRandom, SecureRandom};
use crate::error::{AppError, Result};

pub fn encrypt_aes_gcm(plaintext: &[u8], key: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    let rng = SystemRandom::new();
    
    // Generate nonce
    let mut nonce_bytes = vec![0u8; 12];
    rng.fill(&mut nonce_bytes)
        .map_err(|_| AppError::Crypto("Nonce generation failed".to_string()))?;

    // Encrypt
    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| AppError::Crypto("Key creation failed".to_string()))?;
    
    let key = LessSafeKey::new(unbound_key);
    let nonce = Nonce::try_assume_unique_for_key(&nonce_bytes)
        .map_err(|_| AppError::Crypto("Invalid nonce".to_string()))?;

    let mut ciphertext = plaintext.to_vec();
    key.seal_in_place_append_tag(nonce, Aad::empty(), &mut ciphertext)
        .map_err(|_| AppError::Crypto("Encryption failed".to_string()))?;

    Ok((ciphertext, nonce_bytes))
}

pub fn decrypt_aes_gcm(ciphertext: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>> {
    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| AppError::Crypto("Key creation failed".to_string()))?;
    
    let key = LessSafeKey::new(unbound_key);
    let nonce = Nonce::try_assume_unique_for_key(nonce)
        .map_err(|_| AppError::Crypto("Invalid nonce".to_string()))?;

    let mut plaintext = ciphertext.to_vec();
    key.open_in_place(nonce, Aad::empty(), &mut plaintext)
        .map_err(|_| AppError::Crypto("Decryption failed".to_string()))?;

    let tag_len = 16;
    plaintext.truncate(plaintext.len() - tag_len);

    Ok(plaintext)
}








