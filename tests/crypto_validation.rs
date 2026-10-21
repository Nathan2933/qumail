//! Cryptographic validation used for academic reporting.
//!
//! These tests call real library primitives where the application wrappers
//! are stubs. They do not change the messaging receive path.

use pqc_dilithium::{verify as dilithium_verify, Keypair as DilithiumKeypair};
use pqc_kyber::{decapsulate, encapsulate, keypair};
use qumail::crypto::hybrid::HybridCrypto;
use qumail::crypto::mldsa::{self, MLDSA};
use qumail::crypto::mlkem::{self, MLKEM};
use qumail::crypto::timelock::TimeLock;
use qumail::crypto::utils::{decrypt_aes_gcm, encrypt_aes_gcm};
use ring::rand::SystemRandom;
use ring::signature::{self, KeyPair};

#[test]
fn kyber768_encapsulate_decapsulate_roundtrip() {
    let mut rng = rand::thread_rng();
    let keys = keypair(&mut rng).expect("kyber keygen");
    let (ct, ss_enc) = encapsulate(&keys.public, &mut rng).expect("encaps");
    let ss_dec = decapsulate(&ct, &keys.secret).expect("decaps");
    assert_eq!(ss_enc.as_ref(), ss_dec.as_ref());
    assert_eq!(keys.public.len(), 1184);
    assert_eq!(ct.len(), 1088);
}

#[test]
fn mlkem_wrapper_encapsulate_decapsulate_roundtrip() {
    let kem = MLKEM::new(mlkem::MLKEM_768).unwrap();
    let kp = kem.generate_keypair().unwrap();
    let enc = kem.encapsulate(&kp.public_key).unwrap();
    let ss = kem.decapsulate(&enc.ciphertext, &kp.secret_key).unwrap();
    assert_eq!(enc.shared_secret, ss);
}

#[test]
fn aes256_gcm_encrypt_decrypt_roundtrip() {
    let key = [7u8; 32];
    let plaintext = b"QuMail AES-256-GCM roundtrip";
    let (ct, nonce) = encrypt_aes_gcm(plaintext, &key).unwrap();
    let pt = decrypt_aes_gcm(&ct, &key, &nonce).unwrap();
    assert_eq!(pt, plaintext);
    assert_eq!(nonce.len(), 12);
    assert_eq!(ct.len(), plaintext.len() + 16);
}

#[test]
fn aes256_gcm_wrong_key_fails() {
    let key = [1u8; 32];
    let wrong = [2u8; 32];
    let (ct, nonce) = encrypt_aes_gcm(b"secret", &key).unwrap();
    assert!(decrypt_aes_gcm(&ct, &wrong, &nonce).is_err());
}

#[test]
fn aes256_gcm_tampered_ciphertext_fails() {
    let key = [3u8; 32];
    let (mut ct, nonce) = encrypt_aes_gcm(b"secret-message", &key).unwrap();
    ct[0] ^= 0x01;
    assert!(decrypt_aes_gcm(&ct, &key, &nonce).is_err());
}

#[test]
fn aes256_gcm_authentication_tag_truncated_fails() {
    let key = [4u8; 32];
    let (ct, nonce) = encrypt_aes_gcm(b"tagged", &key).unwrap();
    assert!(ct.len() > 16);
    let truncated = &ct[..ct.len() - 1];
    assert!(decrypt_aes_gcm(truncated, &key, &nonce).is_err());
}

#[test]
fn dilithium3_sign_verify_roundtrip_crate_not_wrapper() {
    let keys = DilithiumKeypair::generate();
    let msg = b"QuMail Dilithium3 message";
    let sig = keys.sign(msg);
    assert!(dilithium_verify(&sig, msg, &keys.public).is_ok());
}

#[test]
fn dilithium3_verify_rejects_wrong_message() {
    let keys = DilithiumKeypair::generate();
    let sig = keys.sign(b"original");
    assert!(dilithium_verify(&sig, b"tampered", &keys.public).is_err());
}

#[test]
fn mldsa_wrapper_sign_verify_roundtrip() {
    let dsa = MLDSA::new(mldsa::MLDSA_65).unwrap();
    let kp = dsa.generate_keypair().unwrap();
    let msg = b"wrapper Dilithium3 message";
    let sig = dsa.sign(msg, &kp.secret_key).unwrap();
    assert!(dsa.verify(msg, &sig.signature, &kp.public_key).unwrap());
}

#[test]
fn mldsa_wrapper_verify_rejects_wrong_message() {
    let dsa = MLDSA::new(mldsa::MLDSA_65).unwrap();
    let kp = dsa.generate_keypair().unwrap();
    let sig = dsa.sign(b"alpha", &kp.secret_key).unwrap();
    let ok = dsa
        .verify(b"completely different message", &sig.signature, &kp.public_key)
        .unwrap();
    assert!(!ok);
}

#[test]
fn ecdsa_p384_sign_verify_roundtrip() {
    let rng = SystemRandom::new();
    let msg = b"QuMail ECDSA-P384 message";
    let pkcs8 = signature::EcdsaKeyPair::generate_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        &rng,
    )
    .unwrap();
    let pair = signature::EcdsaKeyPair::from_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        pkcs8.as_ref(),
        &rng,
    )
    .unwrap();
    let sig = pair.sign(&rng, msg).unwrap();
    let public = signature::UnparsedPublicKey::new(
        &signature::ECDSA_P384_SHA384_ASN1,
        pair.public_key().as_ref(),
    );
    public.verify(msg, sig.as_ref()).expect("ecdsa verify");
}

#[test]
fn ecdsa_p384_verify_rejects_wrong_message() {
    let rng = SystemRandom::new();
    let pkcs8 = signature::EcdsaKeyPair::generate_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        &rng,
    )
    .unwrap();
    let pair = signature::EcdsaKeyPair::from_pkcs8(
        &signature::ECDSA_P384_SHA384_ASN1_SIGNING,
        pkcs8.as_ref(),
        &rng,
    )
    .unwrap();
    let sig = pair.sign(&rng, b"original").unwrap();
    let public = signature::UnparsedPublicKey::new(
        &signature::ECDSA_P384_SHA384_ASN1,
        pair.public_key().as_ref(),
    );
    assert!(public.verify(b"tampered", sig.as_ref()).is_err());
}

#[test]
fn hybrid_sign_verify_roundtrip() {
    let hybrid = HybridCrypto::new().unwrap();
    let (pk, sk) = hybrid.generate_hybrid_keypair().unwrap();
    let msg = b"hybrid signature payload";
    let (pqc_sig, classical_sig) = hybrid.hybrid_sign(msg, &sk).unwrap();
    let status = hybrid.hybrid_verify(msg, &pqc_sig, &classical_sig, &pk).unwrap();
    assert!(status.mldsa_healthy);
    assert!(status.ecdsa_healthy);
    assert!(status.hybrid_mode);
}

#[test]
fn hybrid_encapsulate_then_aes_roundtrip_sender_secret() {
    let hybrid = HybridCrypto::new().unwrap();
    let (pk, _sk) = hybrid.generate_hybrid_keypair().unwrap();
    let enc = hybrid.encapsulate(&pk).unwrap();
    assert_eq!(enc.combined_secret.len(), 32);
    let msg = b"hybrid aes payload";
    let (ct, nonce) = encrypt_aes_gcm(msg, &enc.combined_secret).unwrap();
    let pt = decrypt_aes_gcm(&ct, &enc.combined_secret, &nonce).unwrap();
    assert_eq!(pt, msg);
}

/// Receive-side hybrid KEM is not an inverse of encapsulate: classical ECDH
/// on decapsulate is SHA-384(demo), not `agree_ephemeral`.
#[test]
fn hybrid_decapsulate_does_not_match_encapsulate_secret() {
    let hybrid = HybridCrypto::new().unwrap();
    let (pk, sk) = hybrid.generate_hybrid_keypair().unwrap();
    let enc = hybrid.encapsulate(&pk).unwrap();
    let recovered = hybrid.decapsulate(&sk, &enc).unwrap();
    assert_ne!(
        enc.combined_secret, recovered,
        "if these match, classical receive-side ECDH may have been implemented for real"
    );
}

#[test]
fn time_lock_future_cannot_decrypt() {
    let timelock = TimeLock::new();
    let unlock = chrono::Utc::now() + chrono::Duration::seconds(60);
    let locked = timelock
        .encrypt_time_locked(b"future", unlock)
        .unwrap();
    assert!(!timelock.can_unlock(&locked));
    assert!(timelock.decrypt_time_locked(&locked).is_err());
}
