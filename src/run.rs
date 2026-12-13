use crate::{CommandId, EventSequence, RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};
use std::fmt;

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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl fmt::Debug for RunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RunError")
            .field("code", &self.code)
            .field("message", &"[redacted]")
            .field("retryable", &self.retryable)
            .finish()
    }
}

/// ACP-compatible payload whose body is validated by the ACP schema version in `media_type`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentPayload {
    pub media_type: String,
    #[cfg_attr(feature = "codegen", ts(type = "unknown"))]
    pub body: serde_json::Value,
}

impl fmt::Debug for AgentPayload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AgentPayload")
            .field("media_type", &self.media_type)
            .field("body", &"[redacted]")
            .finish()
    }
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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StopRunCommand {
    pub command_id: CommandId,
    pub run_id: RunId,
    pub reason: String,
}

impl fmt::Debug for StopRunCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StopRunCommand")
            .field("command_id", &self.command_id)
            .field("run_id", &self.run_id)
            .field("reason", &"[redacted]")
            .finish()
    }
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

    #[test]
    fn run_error_and_agent_payload_debug_redact_untrusted_content() {
        let error = RunError {
            code: "provider_failed".to_owned(),
            message: "provider-token-must-not-leak".to_owned(),
            retryable: true,
        };
        let payload = AgentPayload {
            media_type: "application/json".to_owned(),
            body: serde_json::json!({"token": "model-token-must-not-leak"}),
        };
        let stop = StopRunCommand {
            command_id: CommandId("command-1".to_owned()),
            run_id: RunId("run-1".to_owned()),
            reason: "user-prompt-must-not-leak".to_owned(),
        };

        assert!(!format!("{error:?}").contains("provider-token-must-not-leak"));
        assert!(!format!("{payload:?}").contains("model-token-must-not-leak"));
        assert!(!format!("{stop:?}").contains("user-prompt-must-not-leak"));
    }
}
