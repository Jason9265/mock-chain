//! Cryptographic primitives for the blockchain

use sha2::{Sha256, Digest};
use secp256k1::{Secp256k1, Message, SecretKey, PublicKey};
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};
use rand::Rng;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Signature verification failed")]
    InvalidSignature,
    #[error("Invalid public key")]
    InvalidPublicKey,
    #[error("Hash computation error")]
    HashError,
}

/// Compute SHA256 hash of data
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let result = hasher.finalize();
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);
    hash
}

/// Double SHA256 (Bitcoin style)
pub fn double_sha256(data: &[u8]) -> [u8; 32] {
    sha256(&sha256(data))
}

/// Generate a random 32-byte hash
pub fn random_hash() -> [u8; 32] {
    let mut rng = rand::thread_rng();
    let mut hash = [0u8; 32];
    rng.fill(&mut hash);
    hash
}

/// Generate a new secp256k1 key pair
pub fn generate_keypair() -> (secp256k1::SecretKey, secp256k1::PublicKey) {
    let mut rng = rand::thread_rng();
    let mut secret_bytes = [0u8; 32];
    loop {
        secret_bytes = rng.gen();
        if let Ok(secret_key) = secp256k1::SecretKey::from_slice(&secret_bytes) {
            let secp = Secp256k1::new();
            let public_key = secp256k1::PublicKey::from_secret_key(&secp, &secret_key);
            return (secret_key, public_key);
        }
    }
}

/// Sign a message with a secret key, returns (signature_bytes, recovery_id)
pub fn sign_message(message: &[u8], secret_key: &secp256k1::SecretKey) -> (Vec<u8>, u8) {
    let secp = Secp256k1::new();
    let message_hash = sha256(message);
    let message = Message::from_slice(&message_hash).unwrap();
    let recoverable_sig = secp.sign_ecdsa_recoverable(&message, secret_key);
    let (recovery_id, sig_bytes) = recoverable_sig.serialize_compact();
    (sig_bytes.to_vec(), recovery_id.to_i32() as u8)
}

/// Verify a signature and recover the public key
pub fn verify_and_recover(message: &[u8], signature: &[u8], recovery_id: u8) -> Result<secp256k1::PublicKey, CryptoError> {
    let secp = Secp256k1::new();
    let message_hash = sha256(message);
    let message = Message::from_slice(&message_hash).unwrap();

    let recovery_id = RecoveryId::from_i32(recovery_id as i32)
        .map_err(|_| CryptoError::InvalidSignature)?;
    let sig_array: [u8; 64] = signature.try_into().map_err(|_| CryptoError::InvalidSignature)?;
    let recoverable_sig = RecoverableSignature::from_compact(&sig_array, recovery_id)
        .map_err(|_| CryptoError::InvalidSignature)?;

    match secp.recover_ecdsa(&message, &recoverable_sig) {
        Ok(pubkey) => Ok(pubkey),
        Err(_) => Err(CryptoError::InvalidSignature),
    }
}

/// Convert public key to address (hex string)
pub fn public_key_to_address(pubkey: &secp256k1::PublicKey) -> String {
    let pubkey_bytes = pubkey.serialize();
    let hash = sha256(&pubkey_bytes[1..]); // Skip compression byte
    hex::encode(&hash[..20]) // Take first 20 bytes as address
}

/// Convert secret key to address
pub fn secret_key_to_address(secret_key: &secp256k1::SecretKey) -> String {
    let secp = Secp256k1::new();
    let public_key = secp256k1::PublicKey::from_secret_key(&secp, secret_key);
    public_key_to_address(&public_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash() {
        let data = b"hello world";
        let hash = sha256(data);
        assert_eq!(hash.len(), 32);
    }

    #[test]
    fn test_keypair() {
        let (secret, public) = generate_keypair();
        let address = public_key_to_address(&public);
        assert!(!address.is_empty());
        let address_from_secret = secret_key_to_address(&secret);
        assert_eq!(address, address_from_secret);
    }

    #[test]
    fn test_sign_verify() {
        let (secret, public) = generate_keypair();
        let message = b"test message";
        let (sig, recovery) = sign_message(message, &secret);

        let recovered_pubkey = verify_and_recover(message, &sig, recovery).unwrap();
        assert_eq!(recovered_pubkey, public);
    }
}