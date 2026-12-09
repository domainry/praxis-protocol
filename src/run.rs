use crate::{CommandId, EventSequence, RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Running,
    AwaitingInput,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Run {
    pub run_id: RunId,
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub status: RunStatus,
    pub started_at: Option<UnixMillis>,
    pub finished_at: Option<UnixMillis>,
    pub error: Option<RunError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

/// ACP-compatible payload whose body is validated by the ACP schema version in `media_type`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentPayload {
    pub media_type: String,
    #[cfg_attr(feature = "codegen", ts(type = "unknown"))]
    pub body: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
pub enum RunLifecycleCommand {
    Start(StartRunCommand),
    Steer(SteerRunCommand),
    Stop(StopRunCommand),
    Get(GetRunRequest),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartRunCommand {
    pub command_id: CommandId,
    pub run_id: RunId,
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub input: AgentPayload,
    pub after_event_sequence: Option<EventSequence>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SteerRunCommand {
    pub command_id: CommandId,
    pub run_id: RunId,
    pub input: AgentPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StopRunCommand {
    pub command_id: CommandId,
    pub run_id: RunId,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GetRunRequest {
    pub run_id: RunId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunCommandResult {
    pub command_id: CommandId,
    pub run: Run,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunApiSchema {
    pub command: RunLifecycleCommand,
    pub response: RunCommandResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_and_agent_payload_reject_unknown_fields() {
        assert!(
            serde_json::from_value::<Run>(serde_json::json!({
                "runId": "run-1",
                "workspaceId": "workspace-1",
                "sessionId": "session-1",
                "status": "queued",
                "startedAt": null,
                "finishedAt": null,
                "error": null,
                "tenantId": "must-not-be-accepted"
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<AgentPayload>(serde_json::json!({
                "mediaType": "application/json",
                "body": {"open": "payload remains schema-owned by mediaType"},
                "providerToken": "must-not-be-accepted"
            }))
            .is_err()
        );
    }
}
