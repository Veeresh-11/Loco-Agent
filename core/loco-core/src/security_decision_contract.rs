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
    #[serde(default, deserialize_with = "deserialize_present_challenge")]
    approval_challenge: Option<ApprovalChallengeContract>,
}


// Serde's field default handles an omitted property; when the property is present,
// deserialize the concrete object so explicit JSON null is rejected rather than
// being collapsed into None (the schema distinguishes absent from null).
fn deserialize_present_challenge<'de, D>(deserializer: D) -> Result<Option<ApprovalChallengeContract>, D::Error>
where
    D: Deserializer<'de>,
{
    ApprovalChallengeContract::deserialize(deserializer).map(Some)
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

fn bounded_identifier(value: &str) -> bool {
    let length = value.chars().count();
    (1..=128).contains(&length)
}

impl SecurityDecisionContract {
    /// Validate constraints that apply to both inbound and outbound wire values.
    ///
    /// This enforces structural DTO constraints shared with the JSON Schema.
    /// It does not parse RFC3339 timestamps, establish trusted time or expiry
    /// ordering, authenticate the caller, correlate the decision to an
    /// outstanding request, bind the digest to an action, or authorize it.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.contract_version != "1.0" {
            return Err("unsupported security decision contract version");
        }
        if !bounded_identifier(&self.request_id) || !bounded_identifier(&self.proposal_id) {
            return Err("security decision request/proposal identifier is invalid");
        }
        if self.reason_code.is_empty()
            || self.reason_code.len() > 64
            || !self.reason_code.bytes().all(|byte| {
                byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'
            })
        {
            return Err("security decision reason code is invalid");
        }
        if self.message.chars().count() > MAX_SECURITY_DECISION_MESSAGE_CHARS {
            return Err("security decision message exceeds 2000 Unicode scalar values");
        }
        if self.issued_at.is_empty() || self.expires_at.is_empty() {
            return Err("security decision timestamps are required");
        }

        match (&self.decision, &self.approval_challenge) {
            (ContractDecision::ApprovalRequired, None) => {
                return Err("approval_required decisions require an approval challenge");
            }
            (ContractDecision::Deny | ContractDecision::Allow, Some(_)) => {
                return Err("deny/allow decisions must not include an approval challenge");
            }
            _ => {}
        }

        if let Some(challenge) = &self.approval_challenge {
            if !bounded_identifier(&challenge.challenge_id) {
                return Err("approval challenge identifier is invalid");
            }
            if challenge.action_digest.len() != 64
                || !challenge.action_digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err("approval challenge action digest must be 64 hexadecimal characters");
            }
            if challenge.expires_at.is_empty() {
                return Err("approval challenge expiry is required");
            }
        }
        Ok(())
    }

    /// Build the versioned wire response using metadata supplied by the caller.
    /// This constructor does not authenticate the caller or establish trusted
    /// timestamp semantics. Serialization enforces the DTO's structural rules.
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

    fn evaluated_allow() -> SecurityDecision {
        let proposal = ActionProposal {
            contract_version: crate::CONTRACT_VERSION.into(),
            proposal_id: "proposal-read-42".into(),
            task_id: "task-7".into(),
            action: ProposedAction::ReadFile {
                path: "README.md".into(),
                max_bytes: None,
            },
            created_at: "2026-11-18T08:00:00Z".into(),
            reason: None,
        };
        evaluate(&proposal, PolicyConfig::default())
    }

    fn valid_challenge() -> ApprovalChallengeContract {
        ApprovalChallengeContract {
            challenge_id: "challenge-42".into(),
            action_digest: "a".repeat(64),
            expires_at: "2026-11-18T08:02:00Z".into(),
        }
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
            &evaluated_allow(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        let json = serde_json::to_value(wire).unwrap();
        assert_eq!(json["decision"], "allow");
        assert_eq!(json["expiresAt"], "2026-11-18T08:02:00Z");
        assert!(json.get("approvalChallenge").is_none());
    }

    #[test]
    fn approval_required_requires_challenge_for_deserialization_and_serialization() {
        let mut json = wire_json("explanation");
        json["decision"] = serde_json::json!("approval_required");
        assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err());

        let wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn deny_and_allow_forbid_approval_challenges() {
        for decision in ["deny", "allow"] {
            let mut json = wire_json("explanation");
            json["decision"] = serde_json::json!(decision);
            json["approvalChallenge"] = serde_json::to_value(valid_challenge()).unwrap();
            assert!(serde_json::from_value::<SecurityDecisionContract>(json).is_err());

            let mut explicit_null = wire_json("explanation");
            explicit_null["decision"] = serde_json::json!(decision);
            explicit_null["approvalChallenge"] = serde_json::Value::Null;
            assert!(serde_json::from_value::<SecurityDecisionContract>(explicit_null).is_err(),
                "an explicitly present null challenge must not be treated as an omitted property");
        }

        let wire = SecurityDecisionContract::from_evaluation(
            &evaluated_allow(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(valid_challenge()),
        );
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn unknown_fields_are_rejected_at_both_contract_levels() {
        let mut outer = wire_json("explanation");
        outer["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<SecurityDecisionContract>(outer).is_err());

        let mut nested = wire_json("explanation");
        nested["decision"] = serde_json::json!("approval_required");
        nested["approvalChallenge"] = serde_json::to_value(valid_challenge()).unwrap();
        nested["approvalChallenge"]["unexpected"] = serde_json::json!(true);
        assert!(serde_json::from_value::<SecurityDecisionContract>(nested).is_err());
    }

    #[test]
    fn invalid_structural_contract_fields_are_rejected_before_serialization() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated_allow(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        wire.contract_version = "2.0".into();
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn identifiers_and_reason_code_follow_schema_bounds() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated_allow(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        wire.request_id.clear();
        assert!(serde_json::to_value(wire).is_err());

        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated_allow(),
            "r".repeat(129),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        assert!(serde_json::to_value(wire.clone()).is_err());
        wire.request_id = "request-42".into();
        wire.reason_code = "policy-allowed".into();
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn challenge_identifier_digest_and_expiry_follow_schema_bounds() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(valid_challenge()),
        );
        wire.approval_challenge.as_mut().unwrap().challenge_id.clear();
        assert!(serde_json::to_value(wire).is_err());

        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(valid_challenge()),
        );
        wire.approval_challenge.as_mut().unwrap().action_digest = "g".repeat(64);
        assert!(serde_json::to_value(wire).is_err());

        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated(),
            "request-42".into(),
            "2026-11-18T08:01:00Z".into(),
            "2026-11-18T08:02:00Z".into(),
            Some(valid_challenge()),
        );
        wire.approval_challenge.as_mut().unwrap().expires_at.clear();
        assert!(serde_json::to_value(wire).is_err());
    }

    #[test]
    fn empty_decision_timestamps_are_rejected() {
        let mut wire = SecurityDecisionContract::from_evaluation(
            &evaluated_allow(),
            "request-42".into(),
            String::new(),
            "2026-11-18T08:02:00Z".into(),
            None,
        );
        assert!(serde_json::to_value(wire.clone()).is_err());
        wire.issued_at = "2026-11-18T08:01:00Z".into();
        wire.expires_at.clear();
        assert!(serde_json::to_value(wire).is_err());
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
