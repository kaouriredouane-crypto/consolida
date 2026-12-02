//! Key envelopes (ARCHITECTURE §6.1): a random 256-bit data key opens the
//! project database; it is stored only *wrapped*, once per user password
//! and once by the recovery key. Wrapping key = Argon2id(secret, salt),
//! cipher = XChaCha20-Poly1305 with the envelope identity as associated
//! data (an envelope cannot be swapped between users).

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use data_encoding::BASE32_NOPAD;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

/// 256-bit secret key, wiped from memory when dropped.
pub type SecretKey = Zeroizing<[u8; 32]>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CryptoError {
    #[error("random number generator unavailable")]
    Random,
    #[error("invalid key derivation parameters")]
    Params,
    #[error("wrong password or recovery key")]
    Unlock,
    #[error("malformed envelope")]
    Malformed,
}

/// Argon2id parameters, stored with each envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KdfParams {
    pub memory_kib: u32,
    pub iterations: u32,
    pub parallelism: u32,
}

impl KdfParams {
    /// ARCHITECTURE §6.1: m = 64 MiB, t = 3, p = 1.
    pub const PRODUCTION: KdfParams = KdfParams {
        memory_kib: 64 * 1024,
        iterations: 3,
        parallelism: 1,
    };
    /// Fast parameters for unit tests only.
    pub const TEST: KdfParams = KdfParams {
        memory_kib: 256,
        iterations: 1,
        parallelism: 1,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EnvelopeKind {
    Password,
    Recovery,
}

/// The data key, wrapped by a secret (stored in clear in the file header).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope {
    pub kind: EnvelopeKind,
    /// Login of the user for a password envelope; empty for recovery.
    pub owner: String,
    pub kdf: KdfParams,
    /// Hex-encoded salt (16 bytes), nonce (24 bytes) and ciphertext.
    pub salt: String,
    pub nonce: String,
    pub wrapped_key: String,
}

pub fn random_bytes<const N: usize>() -> Result<[u8; N], CryptoError> {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).map_err(|_| CryptoError::Random)?;
    Ok(buf)
}

/// New random data key.
pub fn new_data_key() -> Result<SecretKey, CryptoError> {
    Ok(Zeroizing::new(random_bytes::<32>()?))
}

fn derive(secret: &[u8], salt: &[u8], kdf: KdfParams) -> Result<SecretKey, CryptoError> {
    let params = Params::new(kdf.memory_kib, kdf.iterations, kdf.parallelism, Some(32))
        .map_err(|_| CryptoError::Params)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; 32]);
    argon
        .hash_password_into(secret, salt, out.as_mut())
        .map_err(|_| CryptoError::Params)?;
    Ok(out)
}

fn aad(kind: EnvelopeKind, owner: &str) -> Vec<u8> {
    let tag: &[u8] = match kind {
        EnvelopeKind::Password => b"consolida/password/",
        EnvelopeKind::Recovery => b"consolida/recovery/",
    };
    [tag, owner.as_bytes()].concat()
}

fn decode_hex(text: &str) -> Result<Vec<u8>, CryptoError> {
    data_encoding::HEXLOWER_PERMISSIVE
        .decode(text.as_bytes())
        .map_err(|_| CryptoError::Malformed)
}

/// Wraps `data_key` with `secret` (password or normalized recovery key).
pub fn wrap(
    data_key: &SecretKey,
    secret: &[u8],
    kind: EnvelopeKind,
    owner: &str,
    kdf: KdfParams,
) -> Result<Envelope, CryptoError> {
    let salt = random_bytes::<16>()?;
    let nonce = random_bytes::<24>()?;
    let kek = derive(secret, &salt, kdf)?;
    let cipher = XChaCha20Poly1305::new_from_slice(kek.as_ref()).map_err(|_| CryptoError::Params)?;
    let wrapped = cipher
        .encrypt(
            &XNonce::try_from(&nonce[..]).map_err(|_| CryptoError::Params)?,
            Payload {
                msg: data_key.as_ref(),
                aad: &aad(kind, owner),
            },
        )
        .map_err(|_| CryptoError::Params)?;
    Ok(Envelope {
        kind,
        owner: owner.to_owned(),
        kdf,
        salt: data_encoding::HEXLOWER.encode(&salt),
        nonce: data_encoding::HEXLOWER.encode(&nonce),
        wrapped_key: data_encoding::HEXLOWER.encode(&wrapped),
    })
}

/// Recovers the data key; fails on a wrong secret or a tampered envelope.
pub fn unwrap(envelope: &Envelope, secret: &[u8]) -> Result<SecretKey, CryptoError> {
    let salt = decode_hex(&envelope.salt)?;
    let nonce = decode_hex(&envelope.nonce)?;
    let wrapped = decode_hex(&envelope.wrapped_key)?;
    if nonce.len() != 24 || salt.len() < 16 {
        return Err(CryptoError::Malformed);
    }
    let kek = derive(secret, &salt, envelope.kdf)?;
    let cipher = XChaCha20Poly1305::new_from_slice(kek.as_ref()).map_err(|_| CryptoError::Params)?;
    let mut plain = cipher
        .decrypt(
            &XNonce::try_from(&nonce[..]).map_err(|_| CryptoError::Malformed)?,
            Payload {
                msg: &wrapped,
                aad: &aad(envelope.kind, &envelope.owner),
            },
        )
        .map_err(|_| CryptoError::Unlock)?;
    if plain.len() != 32 {
        plain.zeroize();
        return Err(CryptoError::Malformed);
    }
    let mut key = Zeroizing::new([0u8; 32]);
    key.copy_from_slice(&plain);
    plain.zeroize();
    Ok(key)
}

/// Recovery key: 256 bits of entropy, base32, 13 groups of 4 characters
/// (`ABCD-EFGH-…`), shown once at project creation.
pub fn new_recovery_key() -> Result<Zeroizing<String>, CryptoError> {
    let bytes = Zeroizing::new(random_bytes::<32>()?);
    let encoded = Zeroizing::new(BASE32_NOPAD.encode(bytes.as_ref()));
    let groups: Vec<&str> = encoded
        .as_bytes()
        .chunks(4)
        .filter_map(|c| std::str::from_utf8(c).ok())
        .collect();
    Ok(Zeroizing::new(groups.join("-")))
}

/// Normalized form used as secret: uppercase, without separators, with
/// the usual confusions (0/O, 1/I/L, 8/B) resolved to base32 letters.
pub fn normalize_recovery_key(input: &str) -> Zeroizing<String> {
    Zeroizing::new(
        input
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| match c.to_ascii_uppercase() {
                '0' => 'O',
                '1' => 'I',
                '8' => 'B',
                other => other,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_unwraps_with_the_right_password_only() {
        let key = new_data_key().unwrap();
        let env = wrap(
            &key,
            b"Correct horse battery 42",
            EnvelopeKind::Password,
            "admin",
            KdfParams::TEST,
        )
        .unwrap();
        assert_eq!(*unwrap(&env, b"Correct horse battery 42").unwrap(), *key);
        assert_eq!(unwrap(&env, b"wrong password").unwrap_err(), CryptoError::Unlock);
    }

    #[test]
    fn envelope_is_bound_to_its_owner() {
        let key = new_data_key().unwrap();
        let mut env = wrap(
            &key,
            b"secret-secret!",
            EnvelopeKind::Password,
            "alice",
            KdfParams::TEST,
        )
        .unwrap();
        env.owner = "mallory".into();
        assert_eq!(unwrap(&env, b"secret-secret!").unwrap_err(), CryptoError::Unlock);
    }

    #[test]
    fn tampering_is_detected() {
        let key = new_data_key().unwrap();
        let mut env = wrap(
            &key,
            b"secret-secret!",
            EnvelopeKind::Password,
            "a",
            KdfParams::TEST,
        )
        .unwrap();
        let mut bytes = decode_hex(&env.wrapped_key).unwrap();
        bytes[0] ^= 1;
        env.wrapped_key = data_encoding::HEXLOWER.encode(&bytes);
        assert_eq!(unwrap(&env, b"secret-secret!").unwrap_err(), CryptoError::Unlock);
        env.nonce = "zz".into();
        assert_eq!(
            unwrap(&env, b"secret-secret!").unwrap_err(),
            CryptoError::Malformed
        );
    }

    #[test]
    fn recovery_key_round_trip_with_typing_tolerance() {
        let key = new_data_key().unwrap();
        let recovery = new_recovery_key().unwrap();
        assert_eq!(recovery.split('-').count(), 13);
        let env = wrap(
            &key,
            normalize_recovery_key(&recovery).as_bytes(),
            EnvelopeKind::Recovery,
            "",
            KdfParams::TEST,
        )
        .unwrap();
        let typed = recovery.to_lowercase().replace('-', " ");
        assert_eq!(
            *unwrap(&env, normalize_recovery_key(&typed).as_bytes()).unwrap(),
            *key
        );
    }

    #[test]
    fn production_parameters_match_the_architecture() {
        assert_eq!(
            KdfParams::PRODUCTION,
            KdfParams {
                memory_kib: 65_536,
                iterations: 3,
                parallelism: 1
            }
        );
    }
}
