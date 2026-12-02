//! Hash-chained audit log (ARCHITECTURE §6.4):
//! `hash = SHA-256(prev_hash ‖ seq ‖ ts ‖ user ‖ action ‖ object ‖ before ‖ after)`.
//! Each field is length-prefixed so that no two different entries can
//! produce the same input. `verify` reports the first broken link.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Hash of the (virtual) entry preceding the first one.
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AuditEntry {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub seq: i64,
    /// ISO-8601 UTC timestamp.
    pub ts: String,
    pub user: String,
    pub action: String,
    pub object_type: String,
    pub object_id: String,
    pub before: Option<String>,
    pub after: Option<String>,
    pub prev_hash: String,
    pub hash: String,
}

fn field(hasher: &mut Sha256, value: &[u8]) {
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value);
}

fn optional(hasher: &mut Sha256, value: Option<&str>) {
    match value {
        None => hasher.update([0u8]),
        Some(v) => {
            hasher.update([1u8]);
            field(hasher, v.as_bytes());
        }
    }
}

/// Computes the chained hash of an entry (its `hash` field is ignored).
pub fn compute_hash(e: &AuditEntry) -> String {
    let mut h = Sha256::new();
    field(&mut h, e.prev_hash.as_bytes());
    h.update(e.seq.to_be_bytes());
    for v in [&e.ts, &e.user, &e.action, &e.object_type, &e.object_id] {
        field(&mut h, v.as_bytes());
    }
    optional(&mut h, e.before.as_deref());
    optional(&mut h, e.after.as_deref());
    data_encoding::HEXLOWER.encode(&h.finalize())
}

/// Builds the next entry of the chain.
#[allow(clippy::too_many_arguments)]
pub fn next_entry(
    previous: Option<&AuditEntry>,
    ts: String,
    user: &str,
    action: &str,
    object_type: &str,
    object_id: &str,
    before: Option<String>,
    after: Option<String>,
) -> AuditEntry {
    let mut entry = AuditEntry {
        seq: previous.map(|p| p.seq + 1).unwrap_or(1),
        ts,
        user: user.to_owned(),
        action: action.to_owned(),
        object_type: object_type.to_owned(),
        object_id: object_id.to_owned(),
        before,
        after,
        prev_hash: previous
            .map(|p| p.hash.clone())
            .unwrap_or_else(|| GENESIS.to_owned()),
        hash: String::new(),
    };
    entry.hash = compute_hash(&entry);
    entry
}

/// Result of an integrity check of the whole log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AuditCheck {
    pub intact: bool,
    pub entries: u32,
    /// Sequence number of the first entry that breaks the chain.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub first_break: Option<i64>,
}

/// Recomputes the chain (entries sorted by `seq`).
pub fn verify(entries: &[AuditEntry]) -> AuditCheck {
    let mut expected_prev = GENESIS.to_owned();
    for (index, e) in entries.iter().enumerate() {
        let expected_seq = index as i64 + 1;
        let broken = e.seq != expected_seq || e.prev_hash != expected_prev || compute_hash(e) != e.hash;
        if broken {
            return AuditCheck {
                intact: false,
                entries: entries.len() as u32,
                first_break: Some(e.seq),
            };
        }
        expected_prev = e.hash.clone();
    }
    AuditCheck {
        intact: true,
        entries: entries.len() as u32,
        first_break: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(n: usize) -> Vec<AuditEntry> {
        let mut out: Vec<AuditEntry> = Vec::new();
        for i in 0..n {
            let e = next_entry(
                out.last(),
                format!("2026-12-02T10:0{i}:00Z"),
                "admin",
                "UPDATE",
                "entity",
                "UA",
                Some(format!("{{\"name\":\"v{i}\"}}")),
                Some(format!("{{\"name\":\"v{}\"}}", i + 1)),
            );
            out.push(e);
        }
        out
    }

    #[test]
    fn intact_chain_verifies() {
        let c = chain(5);
        assert_eq!(
            verify(&c),
            AuditCheck {
                intact: true,
                entries: 5,
                first_break: None
            }
        );
        assert_eq!(c[0].prev_hash, GENESIS);
        assert_eq!(c[1].prev_hash, c[0].hash);
    }

    #[test]
    fn any_manual_alteration_is_detected() {
        let mut c = chain(5);
        c[2].after = Some("{\"name\":\"falsifié\"}".into());
        assert_eq!(verify(&c).first_break, Some(3));

        let mut c = chain(5);
        c.remove(1); // deleted entry
        assert_eq!(verify(&c).first_break, Some(3));

        let mut c = chain(5);
        c[3].user = "intrus".into();
        c[3].hash = compute_hash(&c[3]); // re-hashed, but the next link breaks
        assert_eq!(verify(&c).first_break, Some(5));
    }

    #[test]
    fn length_prefix_prevents_field_shifting() {
        let a = next_entry(None, "t".into(), "ab", "c", "o", "i", None, None);
        let b = next_entry(None, "t".into(), "a", "bc", "o", "i", None, None);
        assert_ne!(a.hash, b.hash);
        let n = next_entry(None, "t".into(), "u", "a", "o", "i", None, Some(String::new()));
        let m = next_entry(None, "t".into(), "u", "a", "o", "i", None, None);
        assert_ne!(n.hash, m.hash);
    }
}
