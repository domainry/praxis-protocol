use crate::{ApprovalId, CommandId, DeviceId, RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt::Write;

const TOOL_REQUEST_PAYLOAD_CONTEXT: &str = "praxis-tool-request-payload-v1";
const TOOL_REQUEST_FACT_CONTEXT: &str = "praxis-tool-request-fact-v1";
const MAXIMUM_TOOL_REQUEST_TTL_MILLIS: i64 = 2 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    Expired,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approve,
    Deny,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ToolRequestOrigin {
    ExternalCodingAgent,
    RuntimeTool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ToolCapability {
    WorkspaceRead,
    WorkspaceChange,
    ProcessExecution,
    NetworkAccess,
    IntegrationCall,
    ExternalAgentAction,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ToolRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Low-sensitivity Runtime fact created before a tool permission is resolved.
///
/// The provider, capability, and minimum risk are selected by Runtime-owned code. The
/// external Agent title, prompt, command, arguments, and tool output never cross the
/// Runtime boundary. Their digest still binds the final decision to the exact request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolRequestFact {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub run_id: RunId,
    pub origin: ToolRequestOrigin,
    pub provider: String,
    pub capability: ToolCapability,
    pub minimum_risk: ToolRiskLevel,
    pub payload_digest: String,
    pub request_digest: String,
    pub requested_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ToolRequestFactSigningPayload<'a> {
    workspace_id: &'a WorkspaceId,
    session_id: &'a SessionId,
    run_id: &'a RunId,
    origin: ToolRequestOrigin,
    provider: &'a str,
    capability: ToolCapability,
    minimum_risk: ToolRiskLevel,
    payload_digest: &'a str,
    requested_at: UnixMillis,
    expires_at: UnixMillis,
}

pub fn tool_request_payload_digest(payload: &[u8]) -> String {
    let mut digest = Sha256::new();
    digest.update(TOOL_REQUEST_PAYLOAD_CONTEXT.as_bytes());
    digest.update(b"\n");
    digest.update(payload);
    encode_digest(digest.finalize())
}

pub fn tool_request_fact_signing_payload(fact: &ToolRequestFact) -> serde_json::Result<Vec<u8>> {
    validate_tool_request_fact_fields(fact)?;
    let mut payload = serde_json::to_vec(&ToolRequestFactSigningPayload {
        workspace_id: &fact.workspace_id,
        session_id: &fact.session_id,
        run_id: &fact.run_id,
        origin: fact.origin,
        provider: &fact.provider,
        capability: fact.capability,
        minimum_risk: fact.minimum_risk,
        payload_digest: &fact.payload_digest,
        requested_at: fact.requested_at,
        expires_at: fact.expires_at,
    })?;
    payload.extend_from_slice(b"\n");
    payload.extend_from_slice(TOOL_REQUEST_FACT_CONTEXT.as_bytes());
    Ok(payload)
}

pub fn tool_request_fact_digest(fact: &ToolRequestFact) -> serde_json::Result<String> {
    let payload = tool_request_fact_signing_payload(fact)?;
    Ok(encode_digest(Sha256::digest(payload)))
}

fn encode_digest(digest: impl IntoIterator<Item = u8>) -> String {
    let mut encoded = String::with_capacity(64);
    for byte in digest {
        write!(&mut encoded, "{byte:02x}").expect("writing a SHA-256 digest to String cannot fail");
    }
    encoded
}

pub fn validate_tool_request_fact(fact: &ToolRequestFact) -> serde_json::Result<()> {
    let digest = tool_request_fact_digest(fact)?;
    if digest == fact.request_digest {
        Ok(())
    } else {
        invalid_tool_request_fact()
    }
}

fn validate_tool_request_fact_fields(fact: &ToolRequestFact) -> serde_json::Result<()> {
    let valid = valid_tool_request_identifier(&fact.workspace_id.0)
        && valid_tool_request_identifier(&fact.session_id.0)
        && valid_tool_request_identifier(&fact.run_id.0)
        && valid_tool_request_identifier(&fact.provider)
        && valid_tool_request_digest(&fact.payload_digest)
        && fact.requested_at.0 > 0
        && fact.expires_at.0 > fact.requested_at.0
        && fact.expires_at.0 - fact.requested_at.0 <= MAXIMUM_TOOL_REQUEST_TTL_MILLIS;
    if valid {
        Ok(())
    } else {
        invalid_tool_request_fact()
    }
}

fn invalid_tool_request_fact<T>() -> serde_json::Result<T> {
    Err(serde_json::Error::io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "tool request fact is invalid",
    )))
}

fn valid_tool_request_identifier(value: &str) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 191
        && bytes[0].is_ascii_alphanumeric()
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn valid_tool_request_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .as_bytes()
            .iter()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalRequest {
    pub approval_id: ApprovalId,
    pub tool_request: ToolRequestFact,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(
    tag = "kind",
    content = "authority",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ApprovalDecisionAuthority {
    EnterprisePolicy {
        tenant_id: String,
        policy_revision: String,
    },
    TrustedDevice {
        tenant_id: String,
        user_id: String,
        device_id: DeviceId,
        authorization_revision: String,
        device_key_fingerprint: String,
        policy_revision: String,
    },
}

/// Final governed decision delivered by Control to the Runtime.
///
/// Runtime never reads enterprise role, policy, or device storage. It authenticates the
/// Control caller and checks only immutable Runtime bindings, optimistic version, decision
/// lifetime, and the high-risk trusted-device invariant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResolveApprovalCommand {
    pub command_id: CommandId,
    pub approval_id: ApprovalId,
    pub expected_version: u64,
    pub workspace_id: WorkspaceId,
    pub run_id: RunId,
    pub tool_request_digest: String,
    pub authority: ApprovalDecisionAuthority,
    pub decision: ApprovalDecision,
    pub responded_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalResolution {
    pub approval_id: ApprovalId,
    pub status: ApprovalStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub authority: Option<ApprovalDecisionAuthority>,
    pub resolved_at: UnixMillis,
    pub version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalConflict {
    pub approval_id: ApprovalId,
    pub current_status: ApprovalStatus,
    pub current_version: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "outcome", content = "resolution", rename_all = "snake_case")]
pub enum ResolveApprovalResult {
    Accepted(ApprovalResolution),
    AlreadyResolved(ApprovalResolution),
    Expired(ApprovalResolution),
    Conflict(ApprovalConflict),
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalApiSchema {
    pub request: ApprovalRequest,
    pub resolve_command: ResolveApprovalCommand,
    pub resolve_result: ResolveApprovalResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ToolRequestFactFixture {
        payload: String,
        fact: ToolRequestFact,
        expected_payload_digest: String,
        expected_signing_payload: String,
        expected_request_digest: String,
    }

    fn tool_request_fact_fixture() -> ToolRequestFactFixture {
        serde_json::from_str(include_str!("../fixtures/tool-request-fact-v1.json")).unwrap()
    }

    #[test]
    fn tool_request_fact_matches_cross_language_fixture() {
        let fixture = tool_request_fact_fixture();
        assert_eq!(
            tool_request_payload_digest(fixture.payload.as_bytes()),
            fixture.expected_payload_digest
        );
        assert_eq!(
            tool_request_fact_signing_payload(&fixture.fact).unwrap(),
            fixture.expected_signing_payload.as_bytes()
        );
        assert_eq!(
            tool_request_fact_digest(&fixture.fact).unwrap(),
            fixture.expected_request_digest
        );
        validate_tool_request_fact(&fixture.fact).unwrap();
    }

    #[test]
    fn tool_request_fact_rejects_tampering_and_unbounded_lifetime() {
        let mut fact = tool_request_fact_fixture().fact;
        fact.capability = ToolCapability::WorkspaceRead;
        assert!(validate_tool_request_fact(&fact).is_err());

        let mut fact = tool_request_fact_fixture().fact;
        fact.expires_at = UnixMillis(fact.requested_at.0 + MAXIMUM_TOOL_REQUEST_TTL_MILLIS + 1);
        assert!(tool_request_fact_digest(&fact).is_err());

        let mut fact = tool_request_fact_fixture().fact;
        fact.payload_digest = "A".repeat(64);
        assert!(tool_request_fact_digest(&fact).is_err());
    }

    #[test]
    fn resolve_command_rejects_self_reported_device_fields() {
        let value = serde_json::json!({
            "commandId": "command-1",
            "approvalId": "approval-1",
            "expectedVersion": 0,
            "workspaceId": "workspace-1",
            "runId": "run-1",
            "toolRequestDigest": "0".repeat(64),
            "authority": {
                "kind": "enterprise_policy",
                "authority": {
                    "tenantId": "tenant-1",
                    "policyRevision": "policy-1"
                }
            },
            "decision": "deny",
            "respondedAt": 1,
            "expiresAt": 2,
            "deviceId": "must-not-be-accepted"
        });
        assert!(serde_json::from_value::<ResolveApprovalCommand>(value).is_err());
    }
}
