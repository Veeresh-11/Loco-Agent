//! Wire DTO for the published security-decision contract (v1.0).
//!
//! Policy evaluation remains pure and does not invent timestamps or request IDs.
//! Callers must supply those metadata values from their own trusted context.

use serde::{de::Error as _, ser::Error as _, Deserialize, Deserializer, Serialize, Serializer};

use crate::{DecisionKind, SecurityDecision};

/// Maximum Unicode scalar values permitted in the wire-level explanation.
pub const MAX_SECURITY_DECISION_MESSAGE_CHARS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractDecision {
    Deny,
    ApprovalRequired,
    Allow,
}

impl From<DecisionKind> for ContractDecision {
    fn from(value: DecisionKind) -> Self {
        match value {
            DecisionKind::Deny => Self::Deny,
            DecisionKind::ApprovalRequired => Self::ApprovalRequired,
            DecisionKind::Allow => Self::Allow,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalChallengeContract {
    pub challenge_id: String,
    pub action_digest: String,
    pub expires_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityDecisionContract {
    pub contract_version: String,
    pub request_id: String,
    pub proposal_id: String,
    pub decision: ContractDecision,
    pub reason_code: String,
    pub message: String,
    pub issued_at: String,
    /// Required caller-supplied expiry; consumers still enforce trusted-time semantics.
    pub expires_at: String,
    pub approval_challenge: Option<ApprovalChallengeContract>,
}

// Keep deserialization separate so inbound wire values are validated before
// becoming a SecurityDecisionContract. JSON Schema maxLength counts Unicode
// scalar values; Rust str::chars().count() has the same counting semantics.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SecurityDecisionContractWire {
    contract_version: String,
    request_id: String,
    proposal_id: String,
    decision: ContractDecision,
    reason_code: String,
    message: String,
    issued_at: String,
    expires_at: String,
    approval_challenge: Option<ApprovalChallengeContract>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SecurityDecisionContractRef<'a> {
    contract_version: &'a str,
    request_id: &'a str,
    proposal_id: &'a str,
    decision: &'a ContractDecision,
    reason_code: &'a str,
    message: &'a str,
    issued_at: &'a str,
    expires_at: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    approval_challenge: Option<&'a ApprovalChallengeContract>,
}

impl Serialize for SecurityDecisionContract {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.validate().map_err(S::Error::custom)?;
        SecurityDecisionContractRef {
            contract_version: &self.contract_version,
            request_id: &self.request_id,
            proposal_id: &self.proposal_id,
            decision: &self.decision,
            reason_code: &self.reason_code,
            message: &self.message,
            issued_at: &self.issued_at,
            expires_at: &self.expires_at,
            approval_challenge: self.approval_challenge.as_ref(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SecurityDecisionContract {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let wire = SecurityDecisionContractWire::deserialize(deserializer)?;
        let contract = Self {
            contract_version: wire.contract_version,
            request_id: wire.request_id,
            proposal_id: wire.proposal_id,
            decision: wire.decision,
            reason_code: wire.reason_code,
            message: wire.message,
            issued_at: wire.issued_at,
            expires_at: wire.expires_at,
            approval_challenge: wire.approval_challenge,
        };
        contract.validate().map_err(D::Error::custom)?;
        Ok(contract)
    }
}

impl SecurityDecisionContract {
    /// Validate constraints that apply to both inbound and outbound wire values.
    ///
    /// This enforces schema scalar/string constraints and the decision/challenge
    /// relationship. Timestamp strings remain syntax-checked by schema consumers;
    /// this does not authenticate time, correlate requests, or authorize actions.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.contract_version != "1.0" {
            return Err("unsupported security decision contract version");
        }
        if !(1..=128).contains(&self.request_id.chars().count()) {
            return Err("requestId must contain 1 to 128 Unicode scalar values");
        }
        if !(1..=128).contains(&self.proposal_id.chars().count()) {
            return Err("proposalId must contain 1 to 128 Unicode scalar values");
        }
        if self.reason_code.is_empty()
            || self.reason_code.len() > 64
            || !self.reason_code.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err("reasonCode must match ^[A-Z0-9_]{1,64}$");
        }
        if self.message.chars().count() > MAX_SECURITY_DECISION_MESSAGE_CHARS {
            return Err("security decision message exceeds 2000 Unicode scalar values");
        }
        if let Some(challenge) = &self.approval_challenge {
            if !(1..=128).contains(&challenge.challenge_id.chars().count()) {
                return Err("approvalChallenge.challengeId must contain 1 to 128 Unicode scalar values");
            }
            if challenge.action_digest.len() != 64
                || !challenge.action_digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err("approvalChallenge.actionDigest must contain 64 hexadecimal characters");
            }
        }
        match (&self.decision, self.approval_challenge.is_some()) {
            (ContractDecision::ApprovalRequired, false) => {
                return Err("approval_required decision requires an approval challenge");
            }
            (ContractDecision::Deny | ContractDecision::Allow, true) => {
                return Err("deny and allow decisions must not include an approval challenge");
            }
            _ => {}
        }
        Ok(())
    }

    /// Build the versioned wire response using metadata supplied by the caller.
    /// This constructor does not authenticate the caller, validate timestamps,
    /// or authorize any action; callers must validate before serialization.
    pub fn from_evaluation(
        evaluated: &SecurityDecision,
        request_id: String,
        issued_at: String,
        expires_at: String,
        approval_challenge: Option<ApprovalChallengeContract>,
    ) -> Self {
        Self {
            contract_version: evaluated.contract_version.clone(),
            request_id,
            proposal_id: evaluated.proposal_id.clone(),
            decision: evaluated.decision.clone().into(),
            reason_code: evaluated.reason_code.clone(),
            message: evaluated.message.clone(),
            issued_at,
            expires_at,
            approval_challenge,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{evaluate, ActionProposal, PolicyConfig, ProposedAction};

    fn evaluated() -> SecurityDecision {
        let proposal = ActionProposal {
            contract_version: crate::CONTRACT_VERSION.into(),
            proposal_id: "proposal-42".into(),
            task_id: "task-7".into(),
            action: ProposedAction::ProposePatch {
                path: "src/lib.rs".into(),
                patch: "diff".into(),
                expected_target_sha256: None,
            },
            created_at: "2026-11-18T08:00:00Z".into(),
            reason: Some("Fix a bug".into()),
        };
        evaluate(&proposal, PolicyConfig::default())
    }

    fn wire_json(message: &str) -> serde_json::Value {
        serde_json::json!({
            "contractVersion": "1.0",
            "requestId": "request-42",
            "proposalId": "proposal-42",
            "decision": "deny",
            "reasonCode": "POLICY_DENIED",
            "message": message,
            "issuedAt": "2026-11-18T08:01:00Z",
            "expiresAt": "2026-11-18T08:02:00Z"
        })
    }

    #[test]
    fn wire_decision_serializes_contract_field_names_and_values() {
        let wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(ApprovalChallengeContract {
                challenge_id: "challenge-42".into(),
                action_digest: "a".repeat(64),
                expires_at: "2026-11-18T08:02:00Z".into(),
            }),
        );
        let json = serde_json::to_value(wire).unwrap();
        assert_eq!(json["contractVersion"], "1.0");
        assert_eq!(json["requestId"], "request-42");
        assert_eq!(json["proposalId"], "proposal-42");
        assert_eq!(json["decision"], "approval_required");
        assert_eq!(json["reasonCode"], "PATCH_REQUIRES_APPROVAL");
        assert_eq!(json["issuedAt"], "2026-11-18T08:01:00Z");
        assert_eq!(json["approvalChallenge"]["challengeId"], "challenge-42");
        assert!(json.get("request_id").is_none());
    }

    #[test]
    fn required_expiry_is_serialized_and_optional_challenge_is_omitted() {
        let wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        let json = serde_json::to_value(wire).unwrap();
        assert_eq!(json["expiresAt"], "2026-11-18T08:02:00Z");
        assert!(json.get("approvalChallenge").is_none());
    }

    #[test]
    fn missing_required_expiry_is_rejected_during_deserialization() {
        let mut json = wire_json("explanation");
        json.as_object_mut().unwrap().remove("expiresAt");
        assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err());
    }

    #[test]
    fn missing_required_message_is_rejected_during_deserialization() {
        let mut json = wire_json("explanation");
        json.as_object_mut().unwrap().remove("message");
        assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err());
    }

    #[test]
    fn message_accepts_empty_and_one_scalar_value() {
        for message in ["", "x"] {
            assert!(serde_json::from_value::<SecurityDecisionContract>(wire_json(message)).is_ok());
        }
    }

    #[test]
    fn message_accepts_exactly_2000_unicode_scalar_values() {
        let message = "界".repeat(MAX_SECURITY_DECISION_MESSAGE_CHARS);
        assert_eq!(message.len(), MAX_SECURITY_DECISION_MESSAGE_CHARS * 3);
        assert!(serde_json::from_value::<SecurityDecisionContract>(wire_json(&message)).is_ok());
    }

    #[test]
    fn message_rejects_2001_unicode_scalar_values() {
        let message = "界".repeat(MAX_SECURITY_DECISION_MESSAGE_CHARS + 1);
        assert!(serde_json::from_value::<SecurityDecisionContract>(wire_json(&message)).is_err());
    }

    #[test]
    fn deserialization_requires_challenge_for_approval_required() {
        let mut json = wire_json("explanation");
        json["decision"] = serde_json::json!("approval_required");
        assert!(serde_json::from_value::<SecurityDecisionContract>(json.clone()).is_err());

        json["approvalChallenge"] = serde_json::json!({
            "challengeId": "challenge-42",
            "actionDigest": "a".repeat(64),
            "expiresAt": "2026-11-18T08:02:00Z"
        });
        assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_ok());
    }

    #[test]
    fn deserialization_forbids_challenge_for_deny_and_allow() {
        for decision in ["deny", "allow"] {
            let mut json = wire_json("explanation");
            json["decision"] = serde_json::json!(decision);
            json["approvalChallenge"] = serde_json::json!({
                "challengeId": "challenge-42",
                "actionDigest": "a".repeat(64),
                "expiresAt": "2026-11-18T08:02:00Z"
            });
            assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err(), "{decision}");
        }
    }

    #[test]
    fn serialization_enforces_challenge_decision_relationship() {
        let mut approval = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(ApprovalChallengeContract {
                challenge_id: "challenge-42".into(),
                action_digest: "a".repeat(64),
                expires_at: "2026-11-18T08:02:00Z".into(),
            }),
        );
        assert!(serde_json::to_value(&approval).is_ok());
        approval.approval_challenge = None;
        assert!(serde_json::to_value(&approval).is_err());

        for decision in [ContractDecision::Deny, ContractDecision::Allow] {
            let mut invalid = SecurityDecisionContract::from_evaluation(
                &evaluated(),
                "request-42".into(),
                "2026-11-18T08:01:00Z".into(),
                "2026-11-18T08:02:00Z".into(),
                Some(ApprovalChallengeContract {
                    challenge_id: "challenge-42".into(),
                    action_digest: "a".repeat(64),
                    expires_at: "2026-11-18T08:02:00Z".into(),
                }),
            );
            invalid.decision = decision;
            assert!(serde_json::to_value(&invalid).is_err());
        }
    }

    #[test]
    fn deserialization_rejects_unknown_top_level_and_challenge_fields() {
        let mut top_level = wire_json("explanation");
        top_level["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<SecurityDecisionContract>(top_level).is_err());

        let mut nested = wire_json("explanation");
        nested["decision"] = serde_json::json!("approval_required");
        nested["approvalChallenge"] = serde_json::json!({
            "challengeId": "challenge-42",
            "actionDigest": "a".repeat(64),
            "expiresAt": "2026-11-18T08:02:00Z",
            "unexpected": true
        });
        assert!(serde_json::from_value::<SecurityDecisionContract>(nested).is_err());
    }

    #[test]
    fn deserialization_enforces_schema_scalar_constraints() {
        let mut wrong_version = wire_json("explanation");
        wrong_version["contractVersion"] = serde_json::json!("2.0");
        assert!(serde_json::from_value::<SecurityDecisionContract>(wrong_version).is_err());

        let mut empty_request = wire_json("explanation");
        empty_request["requestId"] = serde_json::json!("");
        assert!(serde_json::from_value::<SecurityDecisionContract>(empty_request).is_err());

        let mut long_proposal = wire_json("explanation");
        long_proposal["proposalId"] = serde_json::json!("p".repeat(129));
        assert!(serde_json::from_value::<SecurityDecisionContract>(long_proposal).is_err());

        let mut bad_reason = wire_json("explanation");
        bad_reason["reasonCode"] = serde_json::json!("bad-reason");
        assert!(serde_json::from_value::<SecurityDecisionContract>(bad_reason).is_err());
    }

    #[test]
    fn deserialization_enforces_approval_challenge_field_constraints() {
        let invalid_values = [
            ("", "a".repeat(64)),
            ("c".repeat(129).as_str(), "a".repeat(64).as_str()),
            ("challenge-42", "g".repeat(64).as_str()),
            ("challenge-42", "a".repeat(63).as_str()),
        ];
        for (challenge_id, action_digest) in invalid_values {
            let mut json = wire_json("explanation");
            json["decision"] = serde_json::json!("approval_required");
            json["approvalChallenge"] = serde_json::json!({
                "challengeId": challenge_id,
                "actionDigest": action_digest,
                "expiresAt": "2026-11-18T08:02:00Z"
            });
            assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err());
        }
    }

    #[test]
    fn serialization_enforces_schema_scalar_constraints() {
        let mut invalid = SecurityDecisionContract::from_evaluation(
            &evaluated(), "request-42".into(), "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(), None,
        );
        invalid.contract_version = "2.0".into();
        assert!(serde_json::to_value(&invalid).is_err());

        invalid.contract_version = "1.0".into();
        invalid.reason_code = "bad-reason".into();
        assert!(serde_json::to_value(&invalid).is_err());

        invalid.reason_code = "VALID_REASON".into();
        invalid.request_id.clear();
        assert!(serde_json::to_value(&invalid).is_err());
    }

    #[test]
    fn supplementary_unicode_characters_count_as_one_scalar_each() {
        let message = "😀".repeat(MAX_SECURITY_DECISION_MESSAGE_CHARS);
        assert_eq!(message.chars().count(), MAX_SECURITY_DECISION_MESSAGE_CHARS);
        assert!(serde_json::from_value::<SecurityDecisionContract>(wire_json(&message)).is_ok());
    }

    #[test]
    fn serialization_rejects_message_over_unicode_scalar_limit() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        wire.message = "😀".repeat(MAX_SECURITY_DECISION_MESSAGE_CHARS + 1);
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn outbound_validation_uses_unicode_scalar_count() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        wire.message = "😀".repeat(MAX_SECURITY_DECISION_MESSAGE_CHARS + 1);
        assert!(wire.validate().is_err());
    }
}
