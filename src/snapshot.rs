use crate::{
    CommandId, MigrationId, NodeId, RuntimeId, RuntimeLease, RuntimeOwnerKey, SnapshotId,
    UnixMillis,
};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SafeCheckpoint {
    pub checkpoint_id: String,
    pub created_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum SnapshotStatus {
    Creating,
    Ready,
    Failed,
    Deleting,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Snapshot {
    pub snapshot_id: SnapshotId,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub runtime_id: RuntimeId,
    pub source_node_id: NodeId,
    pub fencing_token: u64,
    pub checkpoint: SafeCheckpoint,
    pub status: SnapshotStatus,
    pub artifact_upload_id: Option<String>,
    pub content_digest: Option<String>,
    pub size_bytes: Option<u64>,
    pub created_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactUploadPurpose {
    RuntimeSnapshot,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArtifactUploadCapability {
    pub upload_id: String,
    pub bearer_token: String,
    pub purpose: ArtifactUploadPurpose,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
    pub node_id: NodeId,
    pub max_bytes: u64,
    pub expires_at: UnixMillis,
}

impl fmt::Debug for ArtifactUploadCapability {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ArtifactUploadCapability")
            .field("upload_id", &self.upload_id)
            .field("bearer_token", &"[redacted]")
            .field("purpose", &self.purpose)
            .field("runtime_id", &self.runtime_id)
            .field("snapshot_id", &self.snapshot_id)
            .field("node_id", &self.node_id)
            .field("max_bytes", &self.max_bytes)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArtifactUploadReceipt {
    pub upload_id: String,
    pub content_digest: String,
    pub size_bytes: u64,
    pub completed_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ArtifactDownloadPurpose {
    RuntimeSnapshot,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArtifactDownloadCapability {
    pub download_id: String,
    pub bearer_token: String,
    pub purpose: ArtifactDownloadPurpose,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
    pub target_node_id: NodeId,
    pub content_digest: String,
    pub size_bytes: u64,
    pub expires_at: UnixMillis,
}

impl fmt::Debug for ArtifactDownloadCapability {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ArtifactDownloadCapability")
            .field("download_id", &self.download_id)
            .field("bearer_token", &"[redacted]")
            .field("purpose", &self.purpose)
            .field("runtime_owner_key", &self.runtime_owner_key)
            .field("runtime_id", &self.runtime_id)
            .field("snapshot_id", &self.snapshot_id)
            .field("target_node_id", &self.target_node_id)
            .field("content_digest", &self.content_digest)
            .field("size_bytes", &self.size_bytes)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum SnapshotCommand {
    Create(CreateSnapshotCommand),
    Delete(DeleteSnapshotCommand),
    Inspect(InspectSnapshotCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CreateSnapshotCommand {
    pub command_id: CommandId,
    pub snapshot_id: SnapshotId,
    pub lease: RuntimeLease,
    pub checkpoint: SafeCheckpoint,
    pub upload: ArtifactUploadCapability,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteSnapshotCommand {
    pub command_id: CommandId,
    pub snapshot_id: SnapshotId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct InspectSnapshotCommand {
    pub command_id: CommandId,
    pub snapshot_id: SnapshotId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CreateRuntimeSnapshotRequest {
    pub command_id: CommandId,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteRuntimeSnapshotRequest {
    pub command_id: CommandId,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SnapshotCommandAccepted {
    pub command_id: CommandId,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
    pub observed_status: SnapshotStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SnapshotList {
    pub items: Vec<Snapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum MigrationStatus {
    Planned,
    Preparing,
    Transferring,
    Restoring,
    Ready,
    Committed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Migration {
    pub migration_id: MigrationId,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub runtime_id: RuntimeId,
    pub snapshot_id: SnapshotId,
    pub source_node_id: NodeId,
    pub target_node_id: NodeId,
    pub status: MigrationStatus,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
pub enum MigrationCommand {
    Prepare(PrepareMigrationCommand),
    Restore(RestoreMigrationCommand),
    Commit(MigrationIdentityCommand),
    Abort(AbortMigrationCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct PrepareMigrationCommand {
    pub command_id: CommandId,
    pub migration_id: MigrationId,
    pub source_lease: RuntimeLease,
    pub target_node_id: NodeId,
    pub snapshot_id: SnapshotId,
    pub checkpoint: SafeCheckpoint,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RestoreMigrationCommand {
    pub command_id: CommandId,
    pub migration_id: MigrationId,
    pub snapshot_id: SnapshotId,
    pub target_lease: RuntimeLease,
    pub download: ArtifactDownloadCapability,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct MigrationIdentityCommand {
    pub command_id: CommandId,
    pub migration_id: MigrationId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AbortMigrationCommand {
    pub command_id: CommandId,
    pub migration_id: MigrationId,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SnapshotMigrationApiSchema {
    pub snapshot_command: SnapshotCommand,
    pub migration_command: MigrationCommand,
    pub snapshot: Snapshot,
    pub migration: Migration,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SnapshotManagementApiSchema {
    pub create_snapshot_request: CreateRuntimeSnapshotRequest,
    pub delete_snapshot_request: DeleteRuntimeSnapshotRequest,
    pub snapshot_command_accepted: SnapshotCommandAccepted,
    pub snapshot_list: SnapshotList,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_snapshot_rejects_workspace_ownership() {
        let value = serde_json::json!({
            "snapshotId": "snapshot-1",
            "runtimeOwnerKey": "owner-1",
            "runtimeId": "runtime-1",
            "sourceNodeId": "node-1",
            "fencingToken": 1,
            "checkpoint": { "checkpointId": "checkpoint-1", "createdAt": 1 },
            "status": "ready",
            "artifactUploadId": "upload-1",
            "contentDigest": null,
            "sizeBytes": null,
            "createdAt": 1
        });
        assert!(serde_json::from_value::<Snapshot>(value.clone()).is_ok());

        let mut workspace_bound = value;
        workspace_bound["workspaceId"] = serde_json::json!("workspace-1");
        assert!(serde_json::from_value::<Snapshot>(workspace_bound).is_err());
    }

    #[test]
    fn artifact_upload_capability_redacts_bearer_token() {
        let capability = ArtifactUploadCapability {
            upload_id: "upload-1".into(),
            bearer_token: "secret-token".into(),
            purpose: ArtifactUploadPurpose::RuntimeSnapshot,
            runtime_id: RuntimeId("runtime-1".into()),
            snapshot_id: SnapshotId("snapshot-1".into()),
            node_id: NodeId("node-1".into()),
            max_bytes: 1024,
            expires_at: UnixMillis(1),
        };
        let debug = format!("{capability:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("secret-token"));
    }
}
