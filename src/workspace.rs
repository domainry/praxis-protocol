use crate::{
    CommandId, CommandRejection, EnvironmentId, NodeId, OciImage, ProtocolVersion,
    RepositoryBindingId, RuntimeId, RuntimeOwnerKey, RuntimeProfile, UnixMillis, WorkspaceId,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceStatus {
    Pending,
    Starting,
    Ready,
    Stopping,
    Stopped,
    Sleeping,
    Unavailable,
    Failed,
    Deleting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RepositorySource {
    pub clone_url: String,
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceSpec {
    pub display_name: String,
    pub coding_agent_provider: String,
    pub coding_agent_mode: crate::CodingAgentMode,
    pub requested_model_id: Option<String>,
    pub execution_profile: String,
    pub workspace_disk_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub repository_binding_id: Option<RepositoryBindingId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub environment_id: Option<EnvironmentId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub budget_id: Option<String>,
    pub repository: Option<RepositorySource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub workspace_id: WorkspaceId,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub spec: WorkspaceSpec,
    pub status: WorkspaceStatus,
    pub assigned_node_id: Option<NodeId>,
    pub active_runtime_id: Option<RuntimeId>,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum WorkspaceCommand {
    Create(CreateWorkspaceCommand),
    Start(WorkspaceIdentityCommand),
    Stop(WorkspaceIdentityCommand),
    Sleep(WorkspaceIdentityCommand),
    Resume(WorkspaceIdentityCommand),
    Delete(DeleteWorkspaceCommand),
    Get(GetWorkspaceRequest),
    List(ListWorkspacesRequest),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateWorkspaceCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub spec: WorkspaceSpec,
    pub preferred_node_id: Option<NodeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceIdentityCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteWorkspaceCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub delete_data: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GetWorkspaceRequest {
    pub workspace_id: WorkspaceId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ListWorkspacesRequest {
    pub cursor: Option<String>,
    pub limit: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "result", content = "data", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum WorkspaceCommandResult {
    Accepted(WorkspaceCommandAccepted),
    Workspace(Workspace),
    WorkspaceList(WorkspaceList),
    Rejected(CommandRejection),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceCommandAccepted {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub observed_status: WorkspaceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceList {
    pub items: Vec<Workspace>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ControlConfiguration {
    pub protocol_version: ProtocolVersion,
    pub runtime_image: OciImage,
    pub runtime_profiles: Vec<RuntimeProfile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceApiSchema {
    pub request: WorkspaceCommand,
    pub response: WorkspaceCommandResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_workspace_rejects_self_reported_identity_and_runtime_owner() {
        let base = serde_json::json!({
            "commandId": "command-1",
            "workspaceId": "workspace-1",
            "spec": {
                "displayName": "Repository",
                "codingAgentProvider": "codex-acp",
                "codingAgentMode": "auto",
                "requestedModelId": null,
                "executionProfile": "standard",
                "workspaceDiskBytes": 1000000,
                "repository": null
            },
            "preferredNodeId": null
        });
        assert!(serde_json::from_value::<CreateWorkspaceCommand>(base.clone()).is_ok());

        for field in [
            "tenantId",
            "organizationId",
            "ownerUserId",
            "ownerRole",
            "runtimeOwnerKey",
        ] {
            let mut value = base.clone();
            value["spec"][field] = serde_json::json!("attacker-controlled");
            assert!(
                serde_json::from_value::<CreateWorkspaceCommand>(value).is_err(),
                "{field} must come from the verified Principal or Control"
            );
        }
    }
}
