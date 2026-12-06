//! Secrets of a share served on the local network (PRD §12, channel 1;
//! ARCHITECTURE §8).
//!
//! - the **key** of the snapshot is random; it is written only in the
//!   fragment of the link (`#k=…`), which a browser never sends;
//! - the **token** names the share in the path (`/s/<token>`);
//! - the **PIN** (6 digits, drawn at random: decision of 06/12/2026) is
//!   asked by the viewer and checked by the server, which keeps only its
//!   Argon2id hash; after [`MAX_PIN_FAILURES`] wrong PINs the share is
//!   blocked for everyone until its author unblocks it (same decision);
//! - the **QR code** of the link is drawn by the interface from the module
//!   matrix computed here.

use argon2::{Algorithm, Argon2, Params, Version};
use data_encoding::BASE64URL_NOPAD;
use qrcodegen::{QrCode, QrCodeEcc};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::ShareError;
use crate::security::crypto::random_bytes;

/// Digits of a generated PIN (PRD EX-S03: 6 or more).
pub const PIN_LENGTH: usize = 6;
/// Wrong PINs accepted before the share is blocked (ARCHITECTURE §8).
pub const MAX_PIN_FAILURES: u32 = 5;
/// Length of a token in characters (16 random bytes, base64url).
pub const TOKEN_LENGTH: usize = 22;
/// Length of a key in the link (32 random bytes, base64url).
pub const KEY_TEXT_LENGTH: usize = 43;

/// Argon2id parameters of a PIN hash (OWASP: m = 19 MiB, t = 2, p = 1).
/// The hash lives in memory only, while the share is served.
const PIN_MEMORY_KIB: u32 = 19 * 1024;
const PIN_ITERATIONS: u32 = 2;

/// New random key of a snapshot.
pub fn generate_key() -> Result<Zeroizing<[u8; 32]>, ShareError> {
    random_bytes::<32>()
        .map(Zeroizing::new)
        .map_err(|_| ShareError::Random)
}

/// Text of a key, as written in the fragment of a link.
pub fn key_text(key: &[u8; 32]) -> Zeroizing<String> {
    Zeroizing::new(BASE64URL_NOPAD.encode(key))
}

/// Reads a key from the fragment of a link.
pub fn parse_key(text: &str) -> Option<Zeroizing<[u8; 32]>> {
    if text.len() != KEY_TEXT_LENGTH {
        return None;
    }
    let bytes = Zeroizing::new(BASE64URL_NOPAD.decode(text.as_bytes()).ok()?);
    let mut key = Zeroizing::new([0u8; 32]);
    if bytes.len() != 32 {
        return None;
    }
    key.copy_from_slice(&bytes);
    Some(key)
}

/// New token naming a share in a link.
pub fn generate_token() -> Result<String, ShareError> {
    let bytes = random_bytes::<16>().map_err(|_| ShareError::Random)?;
    Ok(BASE64URL_NOPAD.encode(&bytes))
}

/// Whether a path segment can be a token (checked before any lookup).
pub fn is_token(text: &str) -> bool {
    text.len() == TOKEN_LENGTH
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A PIN too easy to guess: one repeated digit, or a run up or down.
fn is_weak(pin: &[u8]) -> bool {
    let steps: Vec<i16> = pin
        .windows(2)
        .map(|w| i16::from(w[1]) - i16::from(w[0]))
        .collect();
    steps.iter().all(|&d| d == 0) || steps.iter().all(|&d| d == 1) || steps.iter().all(|&d| d == -1)
}

/// New PIN of [`PIN_LENGTH`] digits, drawn without bias, never a weak one.
pub fn generate_pin() -> Result<Zeroizing<String>, ShareError> {
    loop {
        let bytes = random_bytes::<32>().map_err(|_| ShareError::Random)?;
        // 250 = 25 × 10: bytes from 250 up are rejected (no bias).
        let digits: Vec<u8> = bytes
            .iter()
            .filter(|&&b| b < 250)
            .take(PIN_LENGTH)
            .map(|b| b % 10)
            .collect();
        if digits.len() == PIN_LENGTH && !is_weak(&digits) {
            return Ok(Zeroizing::new(
                digits.iter().map(|d| char::from(b'0' + d)).collect(),
            ));
        }
    }
}

/// Argon2id hash of a PIN, with its salt (hexadecimal).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinHash {
    pub salt: String,
    pub hash: String,
}

fn pin_digest(pin: &str, salt: &[u8]) -> Result<Zeroizing<[u8; 32]>, ShareError> {
    let params =
        Params::new(PIN_MEMORY_KIB, PIN_ITERATIONS, 1, Some(32)).map_err(|_| ShareError::Malformed)?;
    let mut out = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pin.as_bytes(), salt, out.as_mut())
        .map_err(|_| ShareError::Malformed)?;
    Ok(out)
}

/// Hashes a PIN (when the share starts).
pub fn hash_pin(pin: &str) -> Result<PinHash, ShareError> {
    let salt = random_bytes::<16>().map_err(|_| ShareError::Random)?;
    let digest = pin_digest(pin, &salt)?;
    Ok(PinHash {
        salt: data_encoding::HEXLOWER.encode(&salt),
        hash: data_encoding::HEXLOWER.encode(digest.as_ref()),
    })
}

/// Whether a typed PIN matches its hash. Anything but digits is refused
/// before hashing; the comparison takes the same time for any PIN.
pub fn verify_pin(typed: &str, expected: &PinHash) -> bool {
    let typed: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
    if typed.len() < PIN_LENGTH || typed.len() > 12 || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let (Ok(salt), Ok(hash)) = (
        data_encoding::HEXLOWER.decode(expected.salt.as_bytes()),
        data_encoding::HEXLOWER.decode(expected.hash.as_bytes()),
    ) else {
        return false;
    };
    let Ok(digest) = pin_digest(&typed, &salt) else {
        return false;
    };
    hash.len() == 32
        && digest
            .iter()
            .zip(hash.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// Modules of a QR code, row by row (`true` = dark), drawn by the
/// interface as an SVG of squares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct QrMatrix {
    pub size: u32,
    pub modules: Vec<bool>,
}

/// QR code of a link (error correction M), or `None` if it is too long.
pub fn qr_matrix(text: &str) -> Option<QrMatrix> {
    let qr = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let size = qr.size();
    let modules = (0..size)
        .flat_map(|y| (0..size).map(move |x| (x, y)))
        .map(|(x, y)| qr.get_module(x, y))
        .collect();
    Some(QrMatrix {
        size: u32::try_from(size).ok()?,
        modules,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::{open_with_code, open_with_key, read_header, seal_with_key, Kdf};

    const T0: i64 = 1_765_000_000_000;
    const HOUR: i64 = 3_600_000;

    #[test]
    fn a_snapshot_sealed_with_a_key_opens_with_that_key_only() {
        let key = generate_key().unwrap();
        let text = key_text(&key);
        assert_eq!(text.len(), KEY_TEXT_LENGTH);
        let envelope = seal_with_key(br#"{"v":1}"#, &key, T0, T0 + HOUR).unwrap();
        let header = read_header(&envelope).unwrap();
        assert_eq!(header.kdf, Kdf::Key);
        assert_eq!((header.iter, header.salt.as_str()), (0, ""));
        let parsed = parse_key(&text).unwrap();
        assert_eq!(open_with_key(&envelope, &parsed, T0).unwrap(), br#"{"v":1}"#);
        let other = generate_key().unwrap();
        assert_eq!(open_with_key(&envelope, &other, T0), Err(ShareError::WrongCode));
        assert_eq!(
            open_with_key(&envelope, &key, T0 + HOUR),
            Err(ShareError::Expired)
        );
        // A key envelope is never opened as a code envelope.
        assert_eq!(
            open_with_code(&envelope, "K7MP-4QXD-9TWA", T0),
            Err(ShareError::Malformed)
        );
        assert!(parse_key("short").is_none());
    }

    #[test]
    fn tokens_are_random_and_recognised() {
        let a = generate_token().unwrap();
        assert!(is_token(&a));
        assert_ne!(a, generate_token().unwrap());
        assert!(!is_token("../../etc/passwd"));
        assert!(!is_token(&format!("{a}x")));
    }

    #[test]
    fn pins_have_six_digits_and_are_never_weak() {
        for _ in 0..200 {
            let pin = generate_pin().unwrap();
            assert_eq!(pin.len(), PIN_LENGTH);
            assert!(pin.bytes().all(|b| b.is_ascii_digit()));
            assert!(!is_weak(pin.as_bytes()));
        }
        assert!(is_weak(b"111111"));
        assert!(is_weak(&[1, 2, 3, 4, 5, 6]));
        assert!(is_weak(&[9, 8, 7, 6, 5, 4]));
        assert!(!is_weak(&[4, 8, 1, 5, 9, 2]));
    }

    #[test]
    fn a_pin_is_checked_against_its_hash_only() {
        let hash = hash_pin("481592").unwrap();
        assert!(!hash.hash.contains("481592"));
        assert!(verify_pin("481592", &hash));
        assert!(verify_pin(" 481 592 ", &hash));
        assert!(!verify_pin("481593", &hash));
        assert!(!verify_pin("48159", &hash));
        assert!(!verify_pin("48159a", &hash));
        assert_ne!(hash, hash_pin("481592").unwrap(), "salted");
    }

    #[test]
    fn a_link_gives_a_square_qr_code() {
        let link = format!(
            "http://192.168.1.20:51234/s/{}#k={}",
            "A".repeat(22),
            "B".repeat(43)
        );
        let qr = qr_matrix(&link).unwrap();
        assert_eq!(qr.modules.len(), (qr.size * qr.size) as usize);
        assert!(qr.size >= 21);
        // Finder pattern: the top-left corner module is dark.
        assert!(qr.modules[0]);
    }
}
