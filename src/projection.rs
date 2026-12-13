use crate::{
    ApprovalId, ApprovalStatus, EventId, EventSequence, MessageId, RunId, RunStatus, RuntimeId,
    RuntimeStatus, SessionId, UnixMillis, UsageObservationId, UsageObservationSequence,
    WorkspaceId, WorkspaceStatus,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeFact {
    pub source_event_id: EventId,
    pub workspace_id: WorkspaceId,
    pub source_sequence: EventSequence,
    pub session_id: Option<SessionId>,
    pub occurred_at: UnixMillis,
    pub data: RuntimeFactData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "fact", content = "payload", rename_all = "snake_case")]
pub enum RuntimeFactData {
    WorkspaceStatusChanged(WorkspaceStatusFact),
    RuntimeStatusChanged(RuntimeStatusFact),
    RunCreated(RunCreatedFact),
    RunStatusChanged(RunStatusFact),
    ApprovalRequested(ApprovalRequestedFact),
    ApprovalResolved(ApprovalResolvedFact),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceStatusFact {
    pub previous: WorkspaceStatus,
    pub current: WorkspaceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeStatusFact {
    pub runtime_id: RuntimeId,
    pub previous: RuntimeStatus,
    pub current: RuntimeStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunCreatedFact {
    pub run_id: RunId,
    pub status: RunStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunStatusFact {
    pub run_id: RunId,
    pub previous: RunStatus,
    pub current: RunStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalRequestedFact {
    pub approval_id: ApprovalId,
    pub run_id: RunId,
    pub status: ApprovalStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalResolvedFact {
    pub approval_id: ApprovalId,
    pub status: ApprovalStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GetRuntimeFactsRequest {
    pub workspace_id: WorkspaceId,
    pub after_sequence: Option<EventSequence>,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeFactBatch {
    pub workspace_id: WorkspaceId,
    pub facts: Vec<RuntimeFact>,
    pub last_sequence: EventSequence,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExternalAgentTokenUsage {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExternalAgentUsageObservation {
    pub observation_id: UsageObservationId,
    pub workspace_id: WorkspaceId,
    pub source_sequence: UsageObservationSequence,
    pub session_id: SessionId,
    pub run_id: RunId,
    pub message_id: MessageId,
    pub agent_provider: String,
    pub provider_model: String,
    pub tokens: ExternalAgentTokenUsage,
    pub observed_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GetExternalAgentUsageObservationsRequest {
    pub workspace_id: WorkspaceId,
    pub after_sequence: Option<UsageObservationSequence>,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExternalAgentUsageObservationBatch {
    pub workspace_id: WorkspaceId,
    pub observations: Vec<ExternalAgentUsageObservation>,
    pub last_sequence: UsageObservationSequence,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeProjectionApiSchema {
    pub fact_request: GetRuntimeFactsRequest,
    pub fact_response: RuntimeFactBatch,
    pub usage_request: GetExternalAgentUsageObservationsRequest,
    pub usage_response: ExternalAgentUsageObservationBatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_fact_rejects_sensitive_or_additive_fields() {
        let encoded = serde_json::json!({
            "sourceEventId": "event-1",
            "workspaceId": "workspace-1",
            "sourceSequence": 1,
            "sessionId": "session-1",
            "occurredAt": 1,
            "data": {
                "fact": "run_status_changed",
                "payload": {
                    "runId": "run-1",
                    "previous": "running",
                    "current": "failed",
                    "error": "provider bearer secret"
                }
            }
        });
        assert!(serde_json::from_value::<RuntimeFact>(encoded).is_err());
    }

    #[test]
    fn usage_observation_rejects_enterprise_scope_cost_and_trust() {
        let base = serde_json::json!({
            "observationId": "usage-1",
            "workspaceId": "workspace-1",
            "sourceSequence": 1,
            "sessionId": "session-1",
            "runId": "run-1",
            "messageId": "message-1",
            "agentProvider": "codex-acp",
            "providerModel": "current",
            "tokens": {"input": 10, "output": 20, "cacheRead": 0, "cacheWrite": 0},
            "observedAt": 1
        });
        assert!(serde_json::from_value::<ExternalAgentUsageObservation>(base.clone()).is_ok());
        for field in [
            "tenantId",
            "userId",
            "runtimeId",
            "cost",
            "usageTrusted",
            "prompt",
        ] {
            let mut changed = base.clone();
            changed.as_object_mut().unwrap().insert(
                field.to_owned(),
                serde_json::Value::String("forbidden".to_owned()),
            );
            assert!(serde_json::from_value::<ExternalAgentUsageObservation>(changed).is_err());
        }
    }
}
