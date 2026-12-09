use crate::{
    EnvironmentBlueprintId, EnvironmentId, NodeId, RepositoryBindingId, RunId, RuntimeId,
    RuntimeOwnerKey, SessionId, UnixMillis, WorkspaceId, WorkspaceStatus,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum GitProviderKind {
    Github,
    Gitlab,
    Gitea,
    Generic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum GitProviderConnectionStatus {
    Active,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GitProviderConnection {
    pub git_provider_connection_id: crate::GitProviderConnectionId,
    pub tenant_id: String,
    pub organization_id: String,
    pub display_name: String,
    pub provider: GitProviderKind,
    pub endpoint: String,
    pub credential_secret_id: Option<String>,
    pub status: GitProviderConnectionStatus,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateGitProviderConnectionRequest {
    pub git_provider_connection_id: crate::GitProviderConnectionId,
    pub display_name: String,
    pub provider: GitProviderKind,
    pub endpoint: String,
    pub credential_secret_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GitProviderConnectionList {
    pub items: Vec<GitProviderConnection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RepositoryWorkspacePolicy {
    pub max_environments_per_user: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RepositoryBinding {
    pub repository_binding_id: RepositoryBindingId,
    pub tenant_id: String,
    pub organization_id: String,
    pub display_name: String,
    pub git_provider_connection_id: crate::GitProviderConnectionId,
    pub repository_path: String,
    pub clone_url: String,
    pub default_branch: String,
    pub workspace_policy: RepositoryWorkspacePolicy,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateRepositoryBindingRequest {
    pub repository_binding_id: RepositoryBindingId,
    pub display_name: String,
    pub git_provider_connection_id: crate::GitProviderConnectionId,
    pub repository_path: String,
    pub clone_url: String,
    pub default_branch: String,
    pub workspace_policy: RepositoryWorkspacePolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RepositoryBindingList {
    pub items: Vec<RepositoryBinding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentNetworkPolicy {
    RuntimeDefault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentPersistencePolicy {
    PersistentWorkspace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentBlueprint {
    pub environment_blueprint_id: EnvironmentBlueprintId,
    pub version: u32,
    pub tenant_id: String,
    pub organization_id: String,
    pub display_name: String,
    pub repository_binding_id: RepositoryBindingId,
    pub execution_profile: String,
    pub workspace_disk_bytes: u64,
    pub coding_agent_provider: String,
    pub coding_agent_mode: crate::CodingAgentMode,
    pub requested_model_id: Option<String>,
    pub tool_ids: Vec<String>,
    pub network_policy: EnvironmentNetworkPolicy,
    pub persistence_policy: EnvironmentPersistencePolicy,
    pub created_by_user_id: String,
    pub created_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateEnvironmentBlueprintRequest {
    pub environment_blueprint_id: EnvironmentBlueprintId,
    pub version: u32,
    pub display_name: String,
    pub repository_binding_id: RepositoryBindingId,
    pub execution_profile: String,
    pub workspace_disk_bytes: u64,
    pub coding_agent_provider: String,
    pub coding_agent_mode: crate::CodingAgentMode,
    pub requested_model_id: Option<String>,
    pub tool_ids: Vec<String>,
    pub network_policy: EnvironmentNetworkPolicy,
    pub persistence_policy: EnvironmentPersistencePolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentBlueprintList {
    pub items: Vec<EnvironmentBlueprint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub environment_id: EnvironmentId,
    pub tenant_id: String,
    pub organization_id: String,
    pub owner_user_id: String,
    pub display_name: String,
    pub repository_binding_id: RepositoryBindingId,
    pub environment_blueprint_id: EnvironmentBlueprintId,
    pub blueprint_version: u32,
    pub budget_id: Option<String>,
    pub workspace_id: WorkspaceId,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub workspace_status: WorkspaceStatus,
    pub assigned_node_id: Option<NodeId>,
    pub active_runtime_id: Option<RuntimeId>,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateEnvironmentRequest {
    pub environment_id: EnvironmentId,
    pub display_name: String,
    pub environment_blueprint_id: EnvironmentBlueprintId,
    pub blueprint_version: u32,
    pub budget_id: Option<String>,
    pub preferred_node_id: Option<NodeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentList {
    pub items: Vec<Environment>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum SessionIndexStatus {
    Active,
    Idle,
    Closed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SessionIndex {
    pub session_id: SessionId,
    pub tenant_id: String,
    pub organization_id: String,
    pub owner_user_id: String,
    pub owner_role: String,
    pub workspace_id: WorkspaceId,
    pub environment_id: Option<EnvironmentId>,
    pub status: SessionIndexStatus,
    pub last_run_id: Option<RunId>,
    pub usage_reference: Option<String>,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
    pub last_run_at: Option<UnixMillis>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpsertSessionIndexRequest {
    pub session_id: SessionId,
    pub workspace_id: WorkspaceId,
    pub status: SessionIndexStatus,
    pub last_run_id: Option<RunId>,
    pub usage_reference: Option<String>,
    pub last_run_at: Option<UnixMillis>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SessionIndexList {
    pub items: Vec<SessionIndex>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogScope {
    pub tenant_id: String,
    pub organization_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentApiSchema {
    pub create_git_provider_connection: CreateGitProviderConnectionRequest,
    pub git_provider_connection: GitProviderConnection,
    pub create_repository_binding: CreateRepositoryBindingRequest,
    pub repository_binding: RepositoryBinding,
    pub create_environment_blueprint: CreateEnvironmentBlueprintRequest,
    pub environment_blueprint: EnvironmentBlueprint,
    pub create_environment: CreateEnvironmentRequest,
    pub environment: Environment,
    pub upsert_session_index: UpsertSessionIndexRequest,
    pub session_index: SessionIndex,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn management_create_requests_reject_self_reported_tenant() {
        let base = serde_json::json!({
            "gitProviderConnectionId": "connection-1",
            "displayName": "GitHub",
            "provider": "github",
            "endpoint": "https://github.com",
            "credentialSecretId": null
        });
        assert!(serde_json::from_value::<CreateGitProviderConnectionRequest>(base.clone()).is_ok());

        for field in ["tenantId", "organizationId", "ownerUserId", "ownerRole"] {
            let mut value = base.clone();
            value[field] = serde_json::json!("attacker-controlled");
            assert!(
                serde_json::from_value::<CreateGitProviderConnectionRequest>(value).is_err(),
                "{field} must come from the verified Principal"
            );
        }
    }
}
