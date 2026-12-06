//! Action approval binding prototype.
//!
//! Binds approval evidence to a serialized action digest and checks challenge
//! freshness. This prototype is not cryptographically signed and does not persist
//! challenge consumption. Production must use an authenticated approval channel,
//! protected replay store, and trusted clock.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::ProposedAction;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalChallenge {
    pub challenge_id: String,
    pub action_digest: String,
    pub expires_at_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalError {
    InvalidChallengeId,
    DigestMismatch,
    Expired,
    InvalidDigestFormat,
}

/// SHA-256 of the action's serde JSON serialization. Struct/enum serialization
/// order is deterministic for this Rust model; cross-language callers must use
/// canonical JSON encoding before computing equivalent digests.
pub fn action_digest(action: &ProposedAction) -> Result<String, serde_json::Error> {
    let serialized = serde_json::to_vec(action)?;
    let digest = Sha256::digest(serialized);
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}

fn decode_hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn decode_hex_digest(hex: &str) -> Result<[u8; 32], ApprovalError> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return Err(ApprovalError::InvalidDigestFormat);
    }

    let mut out = [0u8; 32];
    for (index, pair) in bytes.chunks_exact(2).enumerate() {
        let high = decode_hex_nibble(pair[0]).ok_or(ApprovalError::InvalidDigestFormat)?;
        let low = decode_hex_nibble(pair[1]).ok_or(ApprovalError::InvalidDigestFormat)?;
        out[index] = (high << 4) | low;
    }
    Ok(out)
}

/// Create binding data for one proposed action. This is not proof of user
/// approval or cryptographic authentication.
pub fn create_challenge(
    challenge_id: String,
    action: &ProposedAction,
    expires_at_unix: u64,
) -> Result<ApprovalChallenge, serde_json::Error> {
    Ok(ApprovalChallenge {
        challenge_id,
        action_digest: action_digest(action)?,
        expires_at_unix,
    })
}

/// Validate binding to the current action and expiry. The supplied timestamp
/// must come from a trusted caller clock. One-time consumption is not enforced.
pub fn verify_approval_binding(
    challenge: &ApprovalChallenge,
    action: &ProposedAction,
    now_unix: u64,
) -> Result<(), ApprovalError> {
    if challenge.challenge_id.trim().is_empty() {
        return Err(ApprovalError::InvalidChallengeId);
    }
    if now_unix >= challenge.expires_at_unix {
        return Err(ApprovalError::Expired);
    }
    let expected = decode_hex_digest(&challenge.action_digest)?;
    let actual_hex = action_digest(action).map_err(|_| ApprovalError::InvalidDigestFormat)?;
    let actual = decode_hex_digest(&actual_hex)?;
    if !bool::from(expected.ct_eq(&actual)) {
        return Err(ApprovalError::DigestMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ProposedAction {
        ProposedAction::ProposePatch {
            path: "src/lib.rs".into(),
            patch: "small diff".into(),
            expected_target_sha256: Some("a".repeat(64)),
        }
    }

    #[test]
    fn action_digest_is_stable() {
        assert_eq!(action_digest(&sample()).unwrap(), action_digest(&sample()).unwrap());
    }

    #[test]
    fn matching_action_and_fresh_challenge_pass() {
        let action = sample();
        let challenge = create_challenge("ch-1".into(), &action, 500).unwrap();
        assert_eq!(verify_approval_binding(&challenge, &action, 499), Ok(()));
    }

    #[test]
    fn modified_action_fails_binding() {
        let action = sample();
        let challenge = create_challenge("ch-1".into(), &action, 500).unwrap();
        let changed = ProposedAction::ProposePatch {
            path: "src/lib.rs".into(),
            patch: "different diff".into(),
            expected_target_sha256: Some("a".repeat(64)),
        };
        assert_eq!(verify_approval_binding(&challenge, &changed, 499), Err(ApprovalError::DigestMismatch));
    }

    #[test]
    fn expired_challenge_rejected() {
        let action = sample();
        let challenge = create_challenge("ch-1".into(), &action, 500).unwrap();
        assert_eq!(verify_approval_binding(&challenge, &action, 500), Err(ApprovalError::Expired));
    }

    #[test]
    fn blank_challenge_id_rejected() {
        let action = sample();
        let challenge = create_challenge(" ".into(), &action, 500).unwrap();
        assert_eq!(verify_approval_binding(&challenge, &action, 499), Err(ApprovalError::InvalidChallengeId));
    }

    #[test]
    fn malformed_digest_rejected() {
        let action = sample();
        let challenge = ApprovalChallenge { challenge_id: "ch".into(), action_digest: "nope".into(), expires_at_unix: 500 };
        assert_eq!(verify_approval_binding(&challenge, &action, 499), Err(ApprovalError::InvalidDigestFormat));
    }

    #[test]
    fn hex_digest_decoder_rejects_wrong_byte_lengths() {
        assert_eq!(decode_hex_digest(&"a".repeat(63)), Err(ApprovalError::InvalidDigestFormat));
        assert_eq!(decode_hex_digest(&"a".repeat(65)), Err(ApprovalError::InvalidDigestFormat));
    }

    #[test]
    fn hex_digest_decoder_accepts_ascii_upper_and_lowercase() {
        assert_eq!(decode_hex_digest(&"Aa".repeat(32)), Ok([0xaa; 32]));
    }

    #[test]
    fn non_ascii_digest_is_rejected_without_panicking() {
        let action = sample();
        // 64 UTF-8 bytes, with a multibyte character crossing the first
        // two-byte hex-pair boundary. Parsing must reject bytes, not slice
        // the attacker-controlled string at unchecked UTF-8 boundaries.
        let malformed = format!("aé{}", "a".repeat(61));
        assert_eq!(malformed.len(), 64);
        let challenge = ApprovalChallenge {
            challenge_id: "ch".into(),
            action_digest: malformed,
            expires_at_unix: 500,
        };
        assert_eq!(
            verify_approval_binding(&challenge, &action, 499),
            Err(ApprovalError::InvalidDigestFormat)
        );
    }
}
