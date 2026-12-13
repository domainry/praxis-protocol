use crate::{ApprovalDecision, ApprovalId, CommandId, DeviceId, RunId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};
use std::fmt;

const TRUSTED_APPROVAL_CONTEXT: &str = "praxis-trusted-approval-v2";
const MAXIMUM_TRUSTED_APPROVAL_TTL_MILLIS: i64 = 2 * 60 * 1000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedApprovalChallenge {
    pub challenge_id: CommandId,
    pub approval_id: ApprovalId,
    pub expected_version: u64,
    pub workspace_id: WorkspaceId,
    pub run_id: RunId,
    pub tool_request_digest: String,
    pub policy_revision: String,
    pub decision: ApprovalDecision,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceAuthentication {
    pub device_id: DeviceId,
    pub key_fingerprint: String,
    pub signature: String,
}

impl fmt::Debug for DeviceAuthentication {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeviceAuthentication")
            .field("device_id", &self.device_id)
            .field("key_fingerprint", &self.key_fingerprint)
            .field("signature", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedApprovalRequest {
    pub challenge: TrustedApprovalChallenge,
    pub authentication: DeviceAuthentication,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VerifiedTrustedApproval {
    pub challenge: TrustedApprovalChallenge,
    pub tenant_id: String,
    pub user_id: String,
    pub device_id: DeviceId,
    pub authorization_revision: String,
    pub key_fingerprint: String,
    pub verified_at: UnixMillis,
}

pub fn trusted_approval_signing_payload(
    challenge: &TrustedApprovalChallenge,
) -> serde_json::Result<Vec<u8>> {
    validate_trusted_approval_challenge(challenge)?;
    signing_payload(challenge, TRUSTED_APPROVAL_CONTEXT)
}

fn validate_trusted_approval_challenge(
    challenge: &TrustedApprovalChallenge,
) -> serde_json::Result<()> {
    let valid = valid_identifier(&challenge.challenge_id.0)
        && valid_identifier(&challenge.approval_id.0)
        && valid_identifier(&challenge.workspace_id.0)
        && valid_identifier(&challenge.run_id.0)
        && valid_identifier(&challenge.policy_revision)
        && valid_digest(&challenge.tool_request_digest)
        && challenge.issued_at.0 > 0
        && challenge.expires_at.0 > challenge.issued_at.0
        && challenge.expires_at.0 - challenge.issued_at.0 <= MAXIMUM_TRUSTED_APPROVAL_TTL_MILLIS;
    if valid {
        Ok(())
    } else {
        Err(serde_json::Error::io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "trusted approval challenge is invalid",
        )))
    }
}

fn valid_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 191
        && bytes[0].is_ascii_alphanumeric()
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .as_bytes()
            .iter()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn signing_payload<T: Serialize>(value: &T, context: &str) -> serde_json::Result<Vec<u8>> {
    let mut payload = serde_json::to_vec(value)?;
    payload.extend_from_slice(b"\n");
    payload.extend_from_slice(context.as_bytes());
    Ok(payload)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceApiSchema {
    pub trusted_approval_request: TrustedApprovalRequest,
    pub verified_trusted_approval: VerifiedTrustedApproval,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct SigningFixture {
        challenge: TrustedApprovalChallenge,
        expected_payload: String,
    }

    fn signing_fixture() -> SigningFixture {
        serde_json::from_str(include_str!("../fixtures/trusted-approval-signing-v2.json")).unwrap()
    }

    #[test]
    fn signing_payload_matches_cross_language_fixture() {
        let fixture = signing_fixture();
        assert_eq!(
            trusted_approval_signing_payload(&fixture.challenge).unwrap(),
            fixture.expected_payload.as_bytes()
        );
    }

    #[test]
    fn signing_payload_excludes_enterprise_identity_claims() {
        let challenge = TrustedApprovalChallenge {
            challenge_id: CommandId("challenge-1".to_string()),
            approval_id: ApprovalId("approval-1".to_string()),
            expected_version: 0,
            workspace_id: WorkspaceId("workspace-1".to_string()),
            run_id: RunId("run-1".to_string()),
            tool_request_digest: "a".repeat(64),
            policy_revision: "policy-1".to_string(),
            decision: ApprovalDecision::Approve,
            issued_at: UnixMillis(1),
            expires_at: UnixMillis(2),
        };
        let payload =
            String::from_utf8(trusted_approval_signing_payload(&challenge).unwrap()).unwrap();
        assert!(payload.contains("praxis-trusted-approval-v2"));
        assert!(!payload.contains("tenantId"));
        assert!(!payload.contains("userId"));
    }

    #[test]
    fn signing_payload_rejects_ambiguous_or_unbounded_challenges() {
        let mut challenge = signing_fixture().challenge;
        challenge.tool_request_digest = "A".repeat(64);
        assert!(trusted_approval_signing_payload(&challenge).is_err());

        let mut challenge = signing_fixture().challenge;
        challenge.expires_at = UnixMillis(challenge.issued_at.0 + 120_001);
        assert!(trusted_approval_signing_payload(&challenge).is_err());

        let mut challenge = signing_fixture().challenge;
        challenge.policy_revision = "policy revision".to_string();
        assert!(trusted_approval_signing_payload(&challenge).is_err());
    }
}
