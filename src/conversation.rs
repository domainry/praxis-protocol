use crate::{CommandId, EventSequence, Run, RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ConversationContentBlock {
    Text { text: String },
    Image { mime_type: String, data: String },
    Resource { resource: ConversationTextResource },
    ResourceLink { name: String, uri: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationTextResource {
    pub uri: String,
    pub mime_type: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateConversationSessionRequest {
    pub title: Option<String>,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub tags: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationSession {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub title: String,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
    pub last_run: Option<Run>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationSessionList {
    pub workspace_id: WorkspaceId,
    pub sessions: Vec<ConversationSession>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationRevision {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub event_sequence: EventSequence,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubmitConversationPromptRequest {
    pub message_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub admission_artifact: Option<String>,
    pub content: Vec<ConversationContentBlock>,
}

impl std::fmt::Debug for SubmitConversationPromptRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SubmitConversationPromptRequest")
            .field("message_id", &self.message_id)
            .field(
                "admission_artifact",
                &self.admission_artifact.as_ref().map(|_| "[REDACTED]"),
            )
            .field("content", &self.content)
            .finish()
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SteerConversationRunRequest {
    pub message_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub admission_artifact: Option<String>,
    pub expected_run_id: RunId,
    pub content: Vec<ConversationContentBlock>,
}

impl std::fmt::Debug for SteerConversationRunRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SteerConversationRunRequest")
            .field("message_id", &self.message_id)
            .field(
                "admission_artifact",
                &self.admission_artifact.as_ref().map(|_| "[REDACTED]"),
            )
            .field("expected_run_id", &self.expected_run_id)
            .field("content", &self.content)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StopConversationRunRequest {
    pub command_id: CommandId,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationRunAccepted {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub run_id: RunId,
    pub message_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeErrorCode {
    InvalidRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    ConversationRevisionConflict,
    PayloadTooLarge,
    Timeout,
    AdmissionUnavailable,
    UpstreamUnavailable,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeErrorResponse {
    pub code: RuntimeErrorCode,
    pub message: String,
    pub retryable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConversationHttpApiSchema {
    pub create_session_request: CreateConversationSessionRequest,
    pub session: ConversationSession,
    pub session_list: ConversationSessionList,
    pub revision: ConversationRevision,
    pub prompt_request: SubmitConversationPromptRequest,
    pub steer_request: SteerConversationRunRequest,
    pub stop_request: StopConversationRunRequest,
    pub accepted: ConversationRunAccepted,
    pub error: RuntimeErrorResponse,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_artifact_is_optional_on_wire_and_redacted_in_debug() {
        let coding_only = SubmitConversationPromptRequest {
            message_id: "message-1".to_owned(),
            admission_artifact: None,
            content: vec![ConversationContentBlock::Text {
                text: "hello".to_owned(),
            }],
        };
        let coding_only_json = serde_json::to_value(&coding_only).unwrap();
        assert!(coding_only_json.get("admissionArtifact").is_none());

        let enterprise = SubmitConversationPromptRequest {
            admission_artifact: Some("signed-artifact-must-not-leak".to_owned()),
            ..coding_only
        };
        let debug = format!("{enterprise:?}");
        assert!(debug.contains("[REDACTED]"));
        assert!(!debug.contains("must-not-leak"));
        assert_eq!(
            serde_json::to_value(&enterprise).unwrap()["admissionArtifact"],
            "signed-artifact-must-not-leak"
        );
    }

    #[test]
    fn legacy_conversation_context_is_rejected() {
        let error = serde_json::from_value::<SubmitConversationPromptRequest>(serde_json::json!({
            "messageId": "message-1",
            "conversationContext": "legacy",
            "content": [{"type": "text", "text": "hello"}]
        }))
        .unwrap_err();

        assert!(error.to_string().contains("conversationContext"));
    }

    #[test]
    fn stop_command_requires_command_id_and_rejects_unknown_fields() {
        assert!(
            serde_json::from_value::<StopConversationRunRequest>(serde_json::json!({
                "reason": "user requested"
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<StopConversationRunRequest>(serde_json::json!({
                "commandId": "command-1",
                "reason": "user requested",
                "tenantId": "must-not-be-accepted"
            }))
            .is_err()
        );
    }

    #[test]
    fn message_and_error_dtos_reject_unknown_fields() {
        assert!(
            serde_json::from_value::<ConversationContentBlock>(serde_json::json!({
                "type": "text",
                "text": "hello",
                "tenantId": "must-not-be-accepted"
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<RuntimeErrorResponse>(serde_json::json!({
                "code": "internal",
                "message": "Runtime request failed",
                "retryable": false,
                "detail": "secret-bearing upstream error"
            }))
            .is_err()
        );
    }
}
