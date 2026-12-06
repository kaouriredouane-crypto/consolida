//! Encrypted share snapshots (PRD §12, ARCHITECTURE §8).
//!
//! A snapshot is the JSON the interface builds from the pages the user
//! reads (figures already computed by this crate, names already masked).
//! This module compresses it (zlib) and seals it with XChaCha20-Poly1305.
//! The envelope is a single ASCII line, safe to embed in an HTML file:
//!
//! `CSHARE1.<header>.<ciphertext>` (both parts in base64url, unpadded)
//!
//! The header is in clear (the viewer reads the expiry before asking for
//! the code) and is the associated data of the cipher, so it cannot be
//! altered. For a file share (channel 3) the key is derived from a long
//! generated code with PBKDF2-HMAC-SHA256, which the viewer recomputes with
//! `@noble/hashes` (decision of 06/12/2026: 12 generated characters, about
//! 59 bits, on top of 600 000 iterations). For a share served on the
//! local network (channel 1) the key is random: it travels only in the
//! fragment of the link (`#k=…`), never to the server ([`lan`]).

pub mod lan;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use data_encoding::BASE64URL_NOPAD;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::security::crypto::random_bytes;

/// Prefix and format version of an envelope.
pub const ENVELOPE_PREFIX: &str = "CSHARE1";
/// PBKDF2 iterations of a file share (ARCHITECTURE §8).
pub const FILE_ITERATIONS: u32 = 600_000;
/// Largest snapshot accepted, before compression.
pub const MAX_SNAPSHOT_BYTES: usize = 32 * 1024 * 1024;
/// Characters of a generated code: no 0/O, 1/I/L, so that it can be dictated.
pub const CODE_ALPHABET: &[u8; 31] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
/// Characters of a generated code (shown in three groups of four).
pub const CODE_LENGTH: usize = 12;
const MAX_ITERATIONS: u32 = 10_000_000;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShareError {
    #[error("random number generator unavailable")]
    Random,
    #[error("snapshot too large")]
    TooLarge,
    #[error("malformed envelope")]
    Malformed,
    #[error("wrong code")]
    WrongCode,
    #[error("expired")]
    Expired,
}

/// How the key of an envelope is obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kdf {
    /// Key derived from a code (file share).
    #[serde(rename = "PBKDF2-SHA256")]
    Pbkdf2Sha256,
    /// Random key given in the fragment of the link (local network, tunnel).
    #[serde(rename = "KEY")]
    Key,
}

/// Clear header of an envelope (associated data of the cipher).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeHeader {
    pub v: u32,
    pub kdf: Kdf,
    pub iter: u32,
    /// base64url salt (16 bytes).
    pub salt: String,
    /// base64url nonce (24 bytes).
    pub nonce: String,
    /// Creation and expiry dates, in milliseconds since 1970 (UTC).
    pub created: i64,
    pub expires: i64,
}

/// New code, `XXXX-XXXX-XXXX`, drawn without bias from [`CODE_ALPHABET`].
pub fn generate_code() -> Result<String, ShareError> {
    let mut chars = Vec::with_capacity(CODE_LENGTH);
    // 248 = 8 × 31: bytes above are drawn again, so that every character
    // is equally likely.
    while chars.len() < CODE_LENGTH {
        let bytes = random_bytes::<32>().map_err(|_| ShareError::Random)?;
        for b in bytes {
            if b < 248 && chars.len() < CODE_LENGTH {
                chars.push(CODE_ALPHABET[usize::from(b % 31)]);
            }
        }
    }
    let text: String = chars.iter().map(|&c| char::from(c)).collect();
    Ok(format!("{}-{}-{}", &text[0..4], &text[4..8], &text[8..12]))
}

/// Code as typed: case, spaces and dashes are ignored. `None` when it
/// cannot be a generated code.
pub fn normalize_code(typed: &str) -> Option<Zeroizing<String>> {
    let code: String = typed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let ok = code.len() == CODE_LENGTH && code.bytes().all(|b| CODE_ALPHABET.contains(&b));
    ok.then(|| Zeroizing::new(code))
}

fn derive(code: &str, salt: &[u8], iter: u32) -> Result<Zeroizing<[u8; 32]>, ShareError> {
    let code = normalize_code(code).ok_or(ShareError::WrongCode)?;
    let mut key = Zeroizing::new([0u8; 32]);
    pbkdf2::pbkdf2_hmac::<Sha256>(code.as_bytes(), salt, iter, key.as_mut());
    Ok(key)
}

/// Seals a snapshot with a code (file share).
pub fn seal_with_code(
    snapshot: &[u8],
    code: &str,
    created_ms: i64,
    expires_ms: i64,
    iterations: u32,
) -> Result<String, ShareError> {
    if snapshot.len() > MAX_SNAPSHOT_BYTES {
        return Err(ShareError::TooLarge);
    }
    let salt = random_bytes::<16>().map_err(|_| ShareError::Random)?;
    let key = derive(code, &salt, iterations)?;
    seal(
        snapshot,
        &key,
        Kdf::Pbkdf2Sha256,
        iterations,
        &salt,
        created_ms,
        expires_ms,
    )
}

/// Seals a snapshot with a random key (local network, tunnel).
pub fn seal_with_key(
    snapshot: &[u8],
    key: &[u8; 32],
    created_ms: i64,
    expires_ms: i64,
) -> Result<String, ShareError> {
    if snapshot.len() > MAX_SNAPSHOT_BYTES {
        return Err(ShareError::TooLarge);
    }
    seal(snapshot, key, Kdf::Key, 0, &[], created_ms, expires_ms)
}

fn seal(
    snapshot: &[u8],
    key: &[u8; 32],
    kdf: Kdf,
    iterations: u32,
    salt: &[u8],
    created_ms: i64,
    expires_ms: i64,
) -> Result<String, ShareError> {
    let nonce = random_bytes::<24>().map_err(|_| ShareError::Random)?;
    let header = EnvelopeHeader {
        v: 1,
        kdf,
        iter: iterations,
        salt: BASE64URL_NOPAD.encode(salt),
        nonce: BASE64URL_NOPAD.encode(&nonce),
        created: created_ms,
        expires: expires_ms,
    };
    let header_json = serde_json::to_vec(&header).map_err(|_| ShareError::Malformed)?;
    let header_text = BASE64URL_NOPAD.encode(&header_json);
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(snapshot, 6);
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| ShareError::Malformed)?;
    let sealed = cipher
        .encrypt(
            &XNonce::try_from(&nonce[..]).map_err(|_| ShareError::Malformed)?,
            Payload {
                msg: &compressed,
                aad: header_text.as_bytes(),
            },
        )
        .map_err(|_| ShareError::Malformed)?;
    Ok(format!(
        "{ENVELOPE_PREFIX}.{header_text}.{}",
        BASE64URL_NOPAD.encode(&sealed)
    ))
}

/// Header of an envelope, read without the code.
pub fn read_header(envelope: &str) -> Result<EnvelopeHeader, ShareError> {
    let (header, _) = split(envelope)?;
    parse_header(header)
}

fn split(envelope: &str) -> Result<(&str, &str), ShareError> {
    let mut parts = envelope.trim().split('.');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(ENVELOPE_PREFIX), Some(h), Some(c), None) if !h.is_empty() && !c.is_empty() => Ok((h, c)),
        _ => Err(ShareError::Malformed),
    }
}

fn parse_header(text: &str) -> Result<EnvelopeHeader, ShareError> {
    let bytes = BASE64URL_NOPAD
        .decode(text.as_bytes())
        .map_err(|_| ShareError::Malformed)?;
    let header: EnvelopeHeader = serde_json::from_slice(&bytes).map_err(|_| ShareError::Malformed)?;
    let kdf_ok = match header.kdf {
        Kdf::Pbkdf2Sha256 => header.iter > 0 && header.iter <= MAX_ITERATIONS,
        Kdf::Key => header.iter == 0 && header.salt.is_empty(),
    };
    if header.v != 1 || !kdf_ok {
        return Err(ShareError::Malformed);
    }
    Ok(header)
}

/// Opens an envelope with its code (what the viewer does, in JavaScript).
pub fn open_with_code(envelope: &str, code: &str, now_ms: i64) -> Result<Vec<u8>, ShareError> {
    let (header_text, sealed_text) = split(envelope)?;
    let header = parse_header(header_text)?;
    if header.kdf != Kdf::Pbkdf2Sha256 {
        return Err(ShareError::Malformed);
    }
    if now_ms >= header.expires {
        return Err(ShareError::Expired);
    }
    let salt = BASE64URL_NOPAD
        .decode(header.salt.as_bytes())
        .map_err(|_| ShareError::Malformed)?;
    let key = derive(code, &salt, header.iter)?;
    open(header_text, &header, sealed_text, &key)
}

/// Opens an envelope with the key of its link (what the viewer does).
pub fn open_with_key(envelope: &str, key: &[u8; 32], now_ms: i64) -> Result<Vec<u8>, ShareError> {
    let (header_text, sealed_text) = split(envelope)?;
    let header = parse_header(header_text)?;
    if header.kdf != Kdf::Key {
        return Err(ShareError::Malformed);
    }
    if now_ms >= header.expires {
        return Err(ShareError::Expired);
    }
    open(header_text, &header, sealed_text, key)
}

fn open(
    header_text: &str,
    header: &EnvelopeHeader,
    sealed_text: &str,
    key: &[u8; 32],
) -> Result<Vec<u8>, ShareError> {
    let nonce = BASE64URL_NOPAD
        .decode(header.nonce.as_bytes())
        .map_err(|_| ShareError::Malformed)?;
    if nonce.len() != 24 {
        return Err(ShareError::Malformed);
    }
    let sealed = BASE64URL_NOPAD
        .decode(sealed_text.as_bytes())
        .map_err(|_| ShareError::Malformed)?;
    let cipher = XChaCha20Poly1305::new_from_slice(key).map_err(|_| ShareError::Malformed)?;
    let compressed = cipher
        .decrypt(
            &XNonce::try_from(&nonce[..]).map_err(|_| ShareError::Malformed)?,
            Payload {
                msg: &sealed,
                aad: header_text.as_bytes(),
            },
        )
        .map_err(|_| ShareError::WrongCode)?;
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&compressed, MAX_SNAPSHOT_BYTES)
        .map_err(|_| ShareError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_765_000_000_000;
    const HOUR: i64 = 3_600_000;

    #[test]
    fn a_generated_code_has_three_groups_of_four_dictable_characters() {
        let code = generate_code().unwrap();
        assert_eq!(code.len(), 14);
        assert_eq!(code.matches('-').count(), 2);
        assert!(normalize_code(&code).is_some());
        assert!(!code.contains(['0', 'O', '1', 'I', 'L']));
        assert_ne!(code, generate_code().unwrap());
    }

    #[test]
    fn codes_are_read_without_case_spaces_or_dashes() {
        assert_eq!(
            normalize_code(" k7mp-4qxd 9twa ").unwrap().as_str(),
            "K7MP4QXD9TWA"
        );
        assert!(normalize_code("K7MP-4QXD").is_none());
        assert!(normalize_code("K7MP-4QXD-9TW0").is_none());
    }

    #[test]
    fn a_snapshot_opens_only_with_its_code_and_before_its_expiry() {
        let code = generate_code().unwrap();
        let snapshot = br#"{"pages":[{"title":"Synthese"}]}"#.repeat(200);
        let envelope = seal_with_code(&snapshot, &code, T0, T0 + HOUR, 1_000).unwrap();
        assert!(envelope.starts_with("CSHARE1."));
        assert!(envelope
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)));
        assert_eq!(
            open_with_code(&envelope, &code.to_lowercase(), T0).unwrap(),
            snapshot
        );
        let other = generate_code().unwrap();
        assert_eq!(open_with_code(&envelope, &other, T0), Err(ShareError::WrongCode));
        assert_eq!(
            open_with_code(&envelope, &code, T0 + HOUR),
            Err(ShareError::Expired)
        );
        let header = read_header(&envelope).unwrap();
        assert_eq!(
            (header.created, header.expires, header.iter),
            (T0, T0 + HOUR, 1_000)
        );
        // Compression: a repetitive snapshot shrinks.
        assert!(envelope.len() < snapshot.len());
    }

    #[test]
    fn the_clear_header_cannot_be_altered() {
        let code = generate_code().unwrap();
        let envelope = seal_with_code(b"{}", &code, T0, T0 + HOUR, 1_000).unwrap();
        let parts: Vec<&str> = envelope.split('.').collect();
        let mut header = read_header(&envelope).unwrap();
        header.expires += 365 * 24 * HOUR;
        let forged = BASE64URL_NOPAD.encode(&serde_json::to_vec(&header).unwrap());
        let envelope = format!("{}.{forged}.{}", parts[0], parts[2]);
        assert_eq!(open_with_code(&envelope, &code, T0), Err(ShareError::WrongCode));
        assert_eq!(read_header("CSHARE1.x"), Err(ShareError::Malformed));
        assert_eq!(read_header("OTHER.a.b"), Err(ShareError::Malformed));
    }

    #[test]
    fn pbkdf2_matches_the_published_test_vector() {
        // RFC 7914 §11: PBKDF2-HMAC-SHA256("passwd", "salt", 1, 64), first 32 bytes.
        let mut key = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<Sha256>(b"passwd", b"salt", 1, &mut key);
        assert_eq!(
            data_encoding::HEXLOWER.encode(&key),
            "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc"
        );
    }

    #[test]
    fn oversized_snapshots_are_refused() {
        let big = vec![b' '; MAX_SNAPSHOT_BYTES + 1];
        assert_eq!(
            seal_with_code(&big, "K7MP-4QXD-9TWA", T0, T0 + HOUR, 1),
            Err(ShareError::TooLarge)
        );
    }
}
