use crate::{ApprovalId, CommandId, DeviceId, RunId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalRequest {
    pub approval_id: ApprovalId,
    pub workspace_id: WorkspaceId,
    pub run_id: RunId,
    pub title: String,
    pub description: String,
    pub requested_at: UnixMillis,
    pub expires_at: Option<UnixMillis>,
    pub version: u64,
}

/// Optimistic version makes the first valid device response the only accepted response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResolveApprovalCommand {
    pub command_id: CommandId,
    pub approval_id: ApprovalId,
    pub expected_version: u64,
    pub device_id: DeviceId,
    pub decision: ApprovalDecision,
    pub responded_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalResolution {
    pub approval_id: ApprovalId,
    pub status: ApprovalStatus,
    pub resolved_by_device_id: Option<DeviceId>,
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

    #[test]
    fn resolve_command_requires_command_id_and_rejects_unknown_fields() {
        let missing_command_id = serde_json::json!({
            "approvalId": "approval-1",
            "expectedVersion": 0,
            "deviceId": "device-1",
            "decision": "approve",
            "respondedAt": 1
        });
        assert!(serde_json::from_value::<ResolveApprovalCommand>(missing_command_id).is_err());

        let unknown_field = serde_json::json!({
            "commandId": "command-1",
            "approvalId": "approval-1",
            "expectedVersion": 0,
            "deviceId": "device-1",
            "decision": "approve",
            "respondedAt": 1,
            "tenantId": "must-not-be-accepted"
        });
        assert!(serde_json::from_value::<ResolveApprovalCommand>(unknown_field).is_err());
    }
}
