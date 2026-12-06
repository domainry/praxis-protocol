use crate::{
    CommandId, EventSequence, MigrationId, NodeId, RunId, RuntimeLease, SnapshotId, UnixMillis,
    WorkspaceId,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CheckpointKind {
    AgentIdle,
    RunCompleted,
}

/// Durable boundary at which no Shell process is promised to survive a move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SafeCheckpoint {
    pub kind: CheckpointKind,
    pub event_sequence: EventSequence,
    pub completed_run_id: Option<RunId>,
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
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub snapshot_id: SnapshotId,
    pub workspace_id: WorkspaceId,
    pub source_node_id: NodeId,
    pub checkpoint: SafeCheckpoint,
    pub status: SnapshotStatus,
    pub content_digest: Option<String>,
    pub size_bytes: Option<u64>,
    pub created_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteSnapshotCommand {
    pub command_id: CommandId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct InspectSnapshotCommand {
    pub command_id: CommandId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CreateWorkspaceSnapshotRequest {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteWorkspaceSnapshotRequest {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub snapshot_id: SnapshotId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SnapshotCommandAccepted {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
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
#[serde(rename_all = "camelCase")]
pub struct Migration {
    pub migration_id: MigrationId,
    pub workspace_id: WorkspaceId,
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
    pub create_snapshot_request: CreateWorkspaceSnapshotRequest,
    pub delete_snapshot_request: DeleteWorkspaceSnapshotRequest,
    pub snapshot_command_accepted: SnapshotCommandAccepted,
    pub snapshot_list: SnapshotList,
}
