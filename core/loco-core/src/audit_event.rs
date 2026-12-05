//! Typed audit-event contract DTO and conservative field bounds.
//!
//! This module structures audit metadata only. It is not a storage backend,
//! redaction system, or trusted timestamp provider.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AuditScalar {
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditActionType {
    ReadFile,
    ProposePatch,
    RunCommand,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    ProposalReceived,
    PolicyDecision,
    ApprovalRequested,
    ApprovalGranted,
    ApprovalRejected,
    ExecutionStarted,
    ExecutionFinished,
    ExecutionFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditOutcome {
    Allowed,
    Denied,
    ApprovalRequired,
    Success,
    Failure,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuditEvent {
    pub contract_version: String,
    pub event_id: String,
    pub occurred_at: String,
    pub task_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_type: Option<AuditActionType>,
    pub event_type: AuditEventType,
    pub outcome: AuditOutcome,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action_digest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<BTreeMap<String, AuditScalar>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditValidationError {
    UnsupportedContractVersion,
    EmptyOrOversizedIdentifier,
    TooManyDetails,
    InvalidDetailKey,
    OversizedDetailString,
    InvalidReasonCode,
    InvalidDigest,
    InvalidTimestamp,
}


fn digits(bytes: &[u8], start: usize, end: usize) -> Option<u32> {
    let slice = bytes.get(start..end)?;
    if !slice.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(slice).ok()?.parse().ok()
}

/// Validate bounded RFC3339 date-time syntax. This checks syntax/calendar
/// shape only; it does not establish that the clock or timestamp is trusted.
fn is_valid_rfc3339_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if !(20..=64).contains(&bytes.len())
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || bytes.get(10) != Some(&b'T')
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
    {
        return false;
    }

    let Some(year) = digits(bytes, 0, 4) else { return false; };
    let Some(month) = digits(bytes, 5, 7) else { return false; };
    let Some(day) = digits(bytes, 8, 10) else { return false; };
    let Some(hour) = digits(bytes, 11, 13) else { return false; };
    let Some(minute) = digits(bytes, 14, 16) else { return false; };
    let Some(second) = digits(bytes, 17, 19) else { return false; };

    if year == 0 || !(1..=12).contains(&month) || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute) || !(0..=59).contains(&second)
    {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    if day == 0 || day > days_in_month {
        return false;
    }

    let mut pos = 19;
    if bytes.get(pos) == Some(&b'.') {
        pos += 1;
        let fraction_start = pos;
        while bytes.get(pos).is_some_and(u8::is_ascii_digit) {
            pos += 1;
        }
        if pos == fraction_start {
            return false;
        }
    }

    match bytes.get(pos) {
        Some(b'Z') => pos += 1,
        Some(b'+' | b'-') => {
            let Some(offset_hour) = digits(bytes, pos + 1, pos + 3) else { return false; };
            let Some(offset_minute) = digits(bytes, pos + 4, pos + 6) else { return false; };
            if bytes.get(pos + 3) != Some(&b':') || offset_hour > 23 || offset_minute > 59 {
                return false;
            }
            pos += 6;
        }
        _ => return false,
    }
    pos == bytes.len()
}

impl AuditEvent {
    /// Validate bounded metadata fields before an event is serialized or stored.
    /// Does not redact sensitive values or validate timestamp authenticity.
    pub fn validate(&self) -> Result<(), AuditValidationError> {
        if self.contract_version != "1.0" {
            return Err(AuditValidationError::UnsupportedContractVersion);
        }
        if !is_valid_rfc3339_timestamp(&self.occurred_at) {
            return Err(AuditValidationError::InvalidTimestamp);
        }
        for id in [&self.event_id, &self.task_id] {
            if id.trim().is_empty() || id.chars().count() > 128 {
                return Err(AuditValidationError::EmptyOrOversizedIdentifier);
            }
        }
        if self.proposal_id.as_ref().is_some_and(|id| id.chars().count() > 128 || id.trim().is_empty()) {
            return Err(AuditValidationError::EmptyOrOversizedIdentifier);
        }
        if let Some(details) = &self.details {
            if details.len() > 32 {
                return Err(AuditValidationError::TooManyDetails);
            }
            for (key, value) in details {
                if key.trim().is_empty() || key.chars().count() > 128 {
                    return Err(AuditValidationError::InvalidDetailKey);
                }
                if let AuditScalar::String(s) = value {
                    if s.chars().count() > 2000 {
                        return Err(AuditValidationError::OversizedDetailString);
                    }
                }
            }
        }
        if let Some(code) = &self.reason_code {
            if code.is_empty() || code.len() > 64
                || !code.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            {
                return Err(AuditValidationError::InvalidReasonCode);
            }
        }
        if let Some(digest) = &self.action_digest {
            if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(AuditValidationError::InvalidDigest);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event() -> AuditEvent {
        AuditEvent {
            contract_version: "1.0".into(),
            event_id: "event-1".into(),
            occurred_at: "2026-11-18T10:30:00Z".into(),
            task_id: "task-1".into(),
            proposal_id: Some("proposal-1".into()),
            action_type: Some(AuditActionType::ProposePatch),
            event_type: AuditEventType::PolicyDecision,
            outcome: AuditOutcome::ApprovalRequired,
            reason_code: Some("PATCH_REQUIRES_APPROVAL".into()),
            action_digest: Some("a".repeat(64)),
            details: Some(BTreeMap::from([
                ("patchBytes".into(), AuditScalar::Number(512.0)),
                ("policyVersion".into(), AuditScalar::String("proto-1".into())),
            ])),
        }
    }

    #[test]
    fn valid_event_serializes_camel_case_and_validates() {
        let e = event();
        assert_eq!(e.validate(), Ok(()));
        let json = serde_json::to_value(e).unwrap();
        assert_eq!(json["eventType"], "policy_decision");
        assert_eq!(json["actionType"], "propose_patch");
        assert_eq!(json["reasonCode"], "PATCH_REQUIRES_APPROVAL");
    }

    #[test]
    fn more_than_32_details_is_rejected() {
        let mut e = event();
        e.details = Some((0..33).map(|i| (format!("k{i}"), AuditScalar::Number(i as f64))).collect());
        assert_eq!(e.validate(), Err(AuditValidationError::TooManyDetails));
    }

    #[test]
    fn malformed_digest_is_rejected() {
        let mut e = event();
        e.action_digest = Some("not-a-digest".into());
        assert_eq!(e.validate(), Err(AuditValidationError::InvalidDigest));
    }

    #[test]
    fn oversized_string_detail_is_rejected() {
        let mut e = event();
        e.details = Some(BTreeMap::from([("value".into(), AuditScalar::String("x".repeat(2001)))]));
        assert_eq!(e.validate(), Err(AuditValidationError::OversizedDetailString));
    }


    #[test]
    fn accepts_rfc3339_timestamps_with_fraction_and_numeric_offset() {
        let mut e = event();
        for timestamp in [
            "2026-11-18T10:30:00Z",
            "2026-11-18T10:30:00.123+05:30",
            "2024-02-29T23:59:59-00:00",
        ] {
            e.occurred_at = timestamp.into();
            assert_eq!(e.validate(), Ok(()), "{timestamp}");
        }
    }

    #[test]
    fn rejects_invalid_or_oversized_timestamps() {
        let mut e = event();
        for timestamp in [
            "",
            "not-a-date",
            "2026-02-30T10:30:00Z",
            "2026-11-18T10:30:00",
            "2026-11-18T10:30:60Z",
            "2026-11-18t10:30:00Z",
            "2026-11-18T10:30:00z",
            "0000-01-01T00:00:00Z",
            "2026-11-18T10:30:00+24:00",
            "2026-11-18T10:30:00+00:60",
            "2026-11-18 10:30:00Z",
            &"2".repeat(65),
        ] {
            e.occurred_at = timestamp.into();
            assert_eq!(e.validate(), Err(AuditValidationError::InvalidTimestamp), "{timestamp}");
        }
    }

    #[test]
    fn rejects_whitespace_only_identifiers_and_bounded_detail_violations() {
        let mut e = event();
        e.event_id = "   ".into();
        assert_eq!(e.validate(), Err(AuditValidationError::EmptyOrOversizedIdentifier));

        e = event();
        e.proposal_id = Some("  ".into());
        assert_eq!(e.validate(), Err(AuditValidationError::EmptyOrOversizedIdentifier));

        e = event();
        e.details = Some(BTreeMap::from([("k".repeat(129), AuditScalar::Boolean(true))]));
        assert_eq!(e.validate(), Err(AuditValidationError::InvalidDetailKey));

        e = event();
        e.details = Some(BTreeMap::from([("value".into(), AuditScalar::String("é".repeat(2001)))]));
        assert_eq!(e.validate(), Err(AuditValidationError::OversizedDetailString));
    }

    #[test]
    fn optional_audit_fields_accept_explicit_null_during_deserialization() {
        let mut value = serde_json::to_value(event()).unwrap();
        for field in ["proposalId", "actionType", "reasonCode", "actionDigest", "details"] {
            value[field] = serde_json::Value::Null;
        }
        let parsed: AuditEvent = serde_json::from_value(value).unwrap();
        assert_eq!(parsed.validate(), Ok(()));
    }

    #[test]
    fn rejects_unknown_top_level_audit_fields() {
        let mut value = serde_json::to_value(event()).unwrap();
        value["unrecognized"] = serde_json::Value::String("caller supplied".into());
        assert!(serde_json::from_value::<AuditEvent>(value).is_err());
    }

    #[test]
    fn sensitive_content_is_not_automatically_redacted() {
        // This documents the boundary: the DTO cannot determine whether scalar
        // values contain secrets. Redaction/classification is a separate layer.
        let mut e = event();
        e.details = Some(BTreeMap::from([("note".into(), AuditScalar::String("test-token=secret".into()))]));
        assert_eq!(e.validate(), Ok(()));
    }
}
