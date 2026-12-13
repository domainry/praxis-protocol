use crate::{
    AgentPayload, ApprovalRequest, ApprovalResolution, EventId, EventSequence, Run, RunError,
    RunId, RunStatus, RuntimeId, RuntimeStatus, SessionId, UnixMillis, WorkspaceId,
    WorkspaceStatus,
};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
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
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceStatusChanged {
    pub previous: WorkspaceStatus,
    pub current: WorkspaceStatus,
    pub reason: Option<String>,
}

impl fmt::Debug for WorkspaceStatusChanged {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WorkspaceStatusChanged")
            .field("previous", &self.previous)
            .field("current", &self.current)
            .field("reason", &self.reason.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeStatusChanged {
    pub runtime_id: RuntimeId,
    pub previous: RuntimeStatus,
    pub current: RuntimeStatus,
    pub reason: Option<String>,
}

impl fmt::Debug for RuntimeStatusChanged {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeStatusChanged")
            .field("runtime_id", &self.runtime_id)
            .field("previous", &self.previous)
            .field("current", &self.current)
            .field("reason", &self.reason.as_ref().map(|_| "[redacted]"))
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunStatusChanged {
    pub run_id: RunId,
    pub previous: RunStatus,
    pub current: RunStatus,
    pub error: Option<RunError>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentSessionUpdate {
    pub run_id: RunId,
    pub update: AgentPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GetWorkspaceEventsRequest {
    pub workspace_id: WorkspaceId,
    pub after_sequence: Option<EventSequence>,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceEventBatch {
    pub workspace_id: WorkspaceId,
    pub events: Vec<WorkspaceEvent>,
    pub last_sequence: EventSequence,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceEventApiSchema {
    pub request: GetWorkspaceEventsRequest,
    pub response: WorkspaceEventBatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_envelope_and_payload_reject_unknown_fields() {
        assert!(
            serde_json::from_value::<WorkspaceEvent>(serde_json::json!({
                "eventId": "event-1",
                "workspaceId": "workspace-1",
                "sequence": 1,
                "sessionId": null,
                "occurredAt": 1,
                "data": {
                    "event": "run_status_changed",
                    "payload": {
                        "runId": "run-1",
                        "previous": "queued",
                        "current": "running",
                        "error": null
                    }
                },
                "tenantId": "must-not-be-accepted"
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<WorkspaceEventData>(serde_json::json!({
                "event": "run_status_changed",
                "payload": {
                    "runId": "run-1",
                    "previous": "queued",
                    "current": "running",
                    "error": null,
                    "providerToken": "must-not-be-accepted"
                }
            }))
            .is_err()
        );
    }

    #[test]
    fn event_debug_redacts_untrusted_payload_and_status_reason() {
        let payload: WorkspaceEventData = serde_json::from_value(serde_json::json!({
            "event": "agent_session_update",
            "payload": {
                "runId": "run-1",
                "update": {
                    "mediaType": "application/json",
                    "body": {"token": "model-token-must-not-leak"}
                }
            }
        }))
        .unwrap();
        let status = WorkspaceStatusChanged {
            previous: WorkspaceStatus::Pending,
            current: WorkspaceStatus::Ready,
            reason: Some("provider-token-must-not-leak".to_owned()),
        };

        assert!(!format!("{payload:?}").contains("model-token-must-not-leak"));
        assert!(!format!("{status:?}").contains("provider-token-must-not-leak"));
    }
}
