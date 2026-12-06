use crate::{
    AgentPayload, ApprovalRequest, ApprovalResolution, EventId, EventSequence, Migration, Run,
    RunError, RunId, RunStatus, RuntimeId, RuntimeStatus, SessionId, Snapshot, UnixMillis,
    WorkspaceId, WorkspaceStatus,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEvent {
    pub event_id: EventId,
    pub workspace_id: WorkspaceId,
    pub sequence: EventSequence,
    pub session_id: Option<SessionId>,
    pub occurred_at: UnixMillis,
    pub data: WorkspaceEventData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "event", content = "payload", rename_all = "snake_case")]
pub enum WorkspaceEventData {
    WorkspaceStatusChanged(WorkspaceStatusChanged),
    RuntimeStatusChanged(RuntimeStatusChanged),
    RunCreated(Run),
    RunStatusChanged(RunStatusChanged),
    AgentSessionUpdate(AgentSessionUpdate),
    ApprovalRequested(ApprovalRequest),
    ApprovalResolved(ApprovalResolution),
    SnapshotChanged(Snapshot),
    MigrationChanged(Migration),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceStatusChanged {
    pub previous: WorkspaceStatus,
    pub current: WorkspaceStatus,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatusChanged {
    pub runtime_id: RuntimeId,
    pub previous: RuntimeStatus,
    pub current: RuntimeStatus,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RunStatusChanged {
    pub run_id: RunId,
    pub previous: RunStatus,
    pub current: RunStatus,
    pub error: Option<RunError>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentSessionUpdate {
    pub run_id: RunId,
    pub update: AgentPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GetWorkspaceEventsRequest {
    pub workspace_id: WorkspaceId,
    pub after_sequence: Option<EventSequence>,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEventBatch {
    pub workspace_id: WorkspaceId,
    pub events: Vec<WorkspaceEvent>,
    pub last_sequence: EventSequence,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEventApiSchema {
    pub request: GetWorkspaceEventsRequest,
    pub response: WorkspaceEventBatch,
}
