use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use rand::RngCore;
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};

fn derive_key(passphrase: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"\x43\x6c\x69\x70\x56\x61\x75\x6c\x74\x3a\x3a\x41\x45\x53\x32\x35\x36\x47\x43\x4d\x3a\x3a\x76\x31\x3a\x3a");
    hasher.update(passphrase.as_bytes());
    hasher.finalize().into()
}

/// Hashes the Master PIN using Argon2id with a random cryptographic salt.
pub fn hash_passphrase(passphrase: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(passphrase.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("Argon2 hashing failed: {e}"))
}

/// Verifies a Master PIN against a stored Argon2id PHC hash string.
pub fn verify_passphrase(passphrase: &str, stored_hash: &str) -> bool {
    let Ok(parsed_hash) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(passphrase.as_bytes(), &parsed_hash)
        .is_ok()
}

pub fn hash_content(content: &str) -> String {
    hash_bytes(content.as_bytes())
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    BASE64.encode(hasher.finalize())
}

pub fn encrypt(plaintext: &str, passphrase: &str) -> Result<String, String> {
    let key = derive_key(passphrase);
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Failed to initialize cipher: {e}"))?;

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption failed: {e}"))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);

    Ok(BASE64.encode(combined))
}

pub fn decrypt(encoded: &str, passphrase: &str) -> Result<String, String> {
    let combined = BASE64
        .decode(encoded)
        .map_err(|e| format!("Invalid base64 payload: {e}"))?;

    if combined.len() < 13 {
        return Err("Encrypted payload is too short".to_string());
    }

    let (nonce_bytes, ciphertext) = combined.split_at(12);
    let key = derive_key(passphrase);
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("Failed to initialize cipher: {e}"))?;
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext_bytes = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Decryption failed: invalid passphrase or corrupted data".to_string())?;

    String::from_utf8(plaintext_bytes).map_err(|e| format!("Invalid UTF-8 plaintext: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_argon2_pin_hash_and_verify() {
        let pin = "482910";
        let hash = hash_passphrase(pin).expect("Argon2 hash should succeed");
        assert!(hash.starts_with("$argon2"));
        assert!(verify_passphrase(pin, &hash));
        assert!(!verify_passphrase("000000", &hash));
    }

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let secret = "sk_live_51H8xYzAbCdEfGhIjKlMnOpQr";
        let pass = "my-vault-pin-1234";
        let encrypted = encrypt(secret, pass).expect("encryption should succeed");
        assert_ne!(encrypted, secret);

        let decrypted = decrypt(&encrypted, pass).expect("decryption should succeed");
        assert_eq!(decrypted, secret);
        assert!(decrypt(&encrypted, "wrong-pin").is_err());
    }
}
