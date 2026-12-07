use crate::{CommandId, LeaseId, NodeId, RuntimeId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

pub const RUNTIME_BOOTSTRAP_VERSION: u16 = 10;
pub const RUNTIME_CONVERSATION_CONTEXT_VERSION: &str = "domainry-runtime-conversation-v1";
pub const RUNTIME_CONVERSATION_CONTEXT_AUDIENCE: &str = "domainry-code-runtime";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeRepositorySource {
    pub clone_url: String,
    pub revision: Option<String>,
    pub credential_secret_id: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeGitCredential {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for RuntimeGitCredential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeGitCredential")
            .field("username", &"[redacted]")
            .field("password", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeRepositoryBootstrap {
    pub clone_url: String,
    pub revision: Option<String>,
    pub credential: Option<RuntimeGitCredential>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeModelRoute {
    pub route_revision: String,
    pub model_id: String,
    pub provider: String,
    pub provider_model: String,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    #[cfg_attr(feature = "codegen", ts(type = "{ [key: string]: any }"))]
    pub params: BTreeMap<String, Value>,
    pub credential_secret_id: Option<String>,
    pub input_micros_per_million: i64,
    pub output_micros_per_million: i64,
    pub max_output_tokens: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CodingAgentMode {
    Auto,
    Approve,
    SmartApprove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeCodingAgentRoute {
    pub provider: String,
    pub mode: CodingAgentMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CodingAgentAuthenticationState {
    Idle,
    Authenticating,
    AwaitingUser,
    Authenticated,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CodingAgentAuthenticationChallenge {
    pub challenge_id: String,
    pub url: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CodingAgentAuthentication {
    pub provider: String,
    pub method: String,
    pub state: CodingAgentAuthenticationState,
    pub challenge: Option<CodingAgentAuthenticationChallenge>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CodingAgentAuthenticationDecision {
    Accept,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResolveCodingAgentAuthenticationRequest {
    pub challenge_id: String,
    pub decision: CodingAgentAuthenticationDecision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeUsageScope {
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub role: String,
    pub workspace_id: WorkspaceId,
    pub model_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeLaunchPolicy {
    pub coding_agent: RuntimeCodingAgentRoute,
    pub model: RuntimeModelRoute,
    pub usage: RuntimeUsageScope,
    pub repository: Option<RuntimeRepositorySource>,
}

/// External Coding Agent selection injected by a trusted Node when a Runtime starts.
///
/// This type deliberately has no code-generation derives: it is an internal
/// Node-to-Runtime message and must never become a Client API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeCodingAgentBootstrap {
    pub provider: String,
    pub mode: CodingAgentMode,
}

/// Model configuration and Secret values injected by a trusted Node.
///
/// This is separate from `RuntimeCodingAgentBootstrap`: an external Coding
/// Agent Provider owns its tool loop, while this object identifies the model
/// route and model credential selected by the Environment.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeModelBootstrap {
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub secrets: BTreeMap<String, Value>,
}

impl fmt::Debug for RuntimeModelBootstrap {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeModelBootstrap")
            .field("provider", &self.provider)
            .field("model", &self.model)
            .field("secrets", &"[redacted]")
            .finish()
    }
}

/// Guard configuration injected by a trusted Node and retained only in Runtime memory.
///
/// This type deliberately has no code-generation derives because the service token
/// must never become part of a Client API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeGuardBootstrap {
    pub endpoint: String,
    pub service_token: String,
    pub conversation_context_public_key: String,
}

/// Trusted Conversation identity injected by the Node from Control's launch policy.
///
/// This is deliberately separate from the Guard service credential. The credential
/// authenticates the Runtime service, while this scope identifies the Workspace
/// owner whose messages the Runtime is allowed to submit for admission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeConversationScope {
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub role_key: String,
    pub workspace_id: WorkspaceId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeUsageBootstrap {
    pub endpoint: String,
    pub grant_token: String,
    pub input_micros_per_million: i64,
    pub output_micros_per_million: i64,
    pub max_output_tokens: i64,
}

/// Code lifecycle event delivery configuration injected by a trusted Node.
///
/// The static application credential is retained only in Runtime memory and is
/// exchanged at Identity for short-lived, tenant-scoped service tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeCodeEventBootstrap {
    pub identity_endpoint: String,
    pub event_endpoint: String,
    pub application_key: String,
    pub audience: String,
    pub service_credential: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub recipient_user_id: String,
    pub recipient_role: String,
    pub workspace_id: WorkspaceId,
}

/// One-time bootstrap consumed and deleted before a Runtime opens its port.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeBootstrap {
    pub version: u16,
    pub access_secret: String,
    pub coding_agent: RuntimeCodingAgentBootstrap,
    pub model: RuntimeModelBootstrap,
    pub guard: RuntimeGuardBootstrap,
    pub conversation: RuntimeConversationScope,
    pub usage: RuntimeUsageBootstrap,
    pub code_events: RuntimeCodeEventBootstrap,
    pub repository: Option<RuntimeRepositoryBootstrap>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeDriverKind {
    Docker,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct OciImage {
    pub reference: String,
    pub digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeResources {
    pub cpu_millis: u32,
    pub memory_bytes: u64,
    pub workspace_disk_bytes: u64,
    pub pids_limit: u32,
}

/// Desired runtime configuration. Host paths and Docker socket mounts are deliberately absent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSpec {
    pub driver: RuntimeDriverKind,
    pub image: OciImage,
    pub resources: RuntimeResources,
}

/// Exclusive writer lease. Nodes must reject a command whose fencing token is stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeLease {
    pub lease_id: LeaseId,
    pub workspace_id: WorkspaceId,
    pub runtime_id: RuntimeId,
    pub node_id: NodeId,
    pub fencing_token: u64,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeStatus {
    Requested,
    Creating,
    Starting,
    Ready,
    Stopping,
    Stopped,
    Failed,
    Deleting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Runtime {
    pub runtime_id: RuntimeId,
    pub workspace_id: WorkspaceId,
    pub node_id: NodeId,
    pub spec: RuntimeSpec,
    pub status: RuntimeStatus,
    pub lease: RuntimeLease,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeAccess {
    pub token: String,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeConversationSource {
    Desktop,
    Web,
    Mobile,
    Agent,
    Automation,
    Integration,
    Api,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeConversationContextClaims {
    pub contract_version: String,
    pub audience: String,
    pub context_id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub role_key: String,
    pub authorization_revision: String,
    pub capabilities: Vec<String>,
    pub workspace_id: WorkspaceId,
    pub device_id: String,
    pub source: RuntimeConversationSource,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeConversationAccess {
    pub token: String,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeObservation {
    pub runtime: Runtime,
    pub endpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub control_endpoint: Option<String>,
    pub access: Option<RuntimeAccess>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub control_access: Option<RuntimeAccess>,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub active_runs: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub safe_checkpoint: Option<crate::SafeCheckpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceConnection {
    pub workspace_id: WorkspaceId,
    pub runtime_id: RuntimeId,
    pub node_id: NodeId,
    pub endpoint: String,
    pub access: RuntimeAccess,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub relay: Option<crate::RelayAccess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum RuntimeLifecycleCommand {
    Create(CreateRuntimeCommand),
    Start(StartRuntimeCommand),
    Stop(StopRuntimeCommand),
    Delete(DeleteRuntimeCommand),
    Inspect(InspectRuntimeCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CreateRuntimeCommand {
    pub command_id: CommandId,
    pub spec: RuntimeSpec,
    pub lease: RuntimeLease,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StartRuntimeCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    pub launch: RuntimeLaunchPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StopRuntimeCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    pub reason: String,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub sleep: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteRuntimeCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct InspectRuntimeCommand {
    pub command_id: CommandId,
    pub runtime_id: RuntimeId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCommandResult {
    pub command_id: CommandId,
    pub runtime: Runtime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeApiSchema {
    pub command: RuntimeLifecycleCommand,
    pub response: RuntimeCommandResult,
    pub coding_agent_authentication: CodingAgentAuthentication,
    pub resolve_coding_agent_authentication: ResolveCodingAgentAuthenticationRequest,
}
