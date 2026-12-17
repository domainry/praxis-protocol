use crate::{
    CommandId, LeaseId, NodeId, RepositoryBindingId, RuntimeId, RuntimeOwnerKey, UnixMillis,
    WorkspaceId,
};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const RUNTIME_BOOTSTRAP_VERSION: u16 = 14;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RuntimeRepositoryAccess {
    ReadOnly,
    ReadWrite,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeRepositoryRoute {
    pub broker_origin: String,
    pub repository_binding_id: RepositoryBindingId,
    pub binding_revision: String,
    pub checkout_revision: Option<String>,
    pub access: RuntimeRepositoryAccess,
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
    pub model: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeModelInvocationProtocol {
    OpenAiResponses,
    OpenAiChatCompletions,
    AnthropicMessages,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeModelCapability {
    ToolCalling,
    Vision,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeNativeModelRoute {
    pub gateway_origin: String,
    pub route_key: String,
    pub route_revision: String,
    pub invocation_protocol: RuntimeModelInvocationProtocol,
    pub capabilities: Vec<RuntimeModelCapability>,
    pub mode: CodingAgentMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "kind", content = "route", rename_all = "snake_case")]
pub enum RuntimeExecutionRoute {
    ExternalAgent(RuntimeCodingAgentRoute),
    NativeModel(RuntimeNativeModelRoute),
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
pub struct RuntimeWorkspacePolicy {
    pub execution: RuntimeExecutionRoute,
    pub repository: Option<RuntimeRepositoryRoute>,
    pub workspace_disk_bytes: u64,
}

/// One-time credential used by a Runtime to exchange its own ephemeral public key
/// for a user-scoped DPoP principal. The private key is created inside the Runtime
/// and is never part of this protocol.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeIdentityBootstrap {
    pub identity_endpoint: String,
    pub bootstrap_id: String,
    pub bootstrap_secret: String,
    pub audience: String,
    pub execution_profile: String,
    pub expires_at: UnixMillis,
}

impl fmt::Debug for RuntimeIdentityBootstrap {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeIdentityBootstrap")
            .field("identity_endpoint", &self.identity_endpoint)
            .field("bootstrap_id", &self.bootstrap_id)
            .field("bootstrap_secret", &"[redacted]")
            .field("audience", &self.audience)
            .field("execution_profile", &self.execution_profile)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// One-time bootstrap consumed and deleted before a Runtime opens its port.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeBootstrap {
    pub version: u16,
    pub access_secret: String,
    pub runtime_id: RuntimeId,
    pub runtime_owner_key: RuntimeOwnerKey,
    pub identity: RuntimeIdentityBootstrap,
}

impl fmt::Debug for RuntimeBootstrap {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeBootstrap")
            .field("version", &self.version)
            .field("access_secret", &"[redacted]")
            .field("runtime_id", &self.runtime_id)
            .field("runtime_owner_key", &self.runtime_owner_key)
            .field("identity", &self.identity)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeDriverKind {
    Docker,
    Podman,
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
    pub volume_bytes: u64,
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
    pub security_profile_revision: String,
    pub network_policy_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeProfile {
    pub execution_profile: String,
    pub resources: RuntimeResources,
    pub idle_timeout_seconds: Option<u32>,
}

/// Exclusive writer lease. Nodes must reject a command whose fencing token is stale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeLease {
    pub lease_id: LeaseId,
    pub runtime_owner_key: RuntimeOwnerKey,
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
    pub runtime_owner_key: RuntimeOwnerKey,
    pub node_id: NodeId,
    pub spec: RuntimeSpec,
    pub status: RuntimeStatus,
    pub lease: RuntimeLease,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeInstanceIdentity {
    pub runtime_id: RuntimeId,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeAccess {
    pub token: String,
    pub expires_at: UnixMillis,
}

impl fmt::Debug for RuntimeAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeAccess")
            .field("token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceAccessProfile {
    WorkspaceClientV1,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceAccess {
    pub workspace_id: WorkspaceId,
    pub profile: WorkspaceAccessProfile,
    pub token: String,
    pub expires_at: UnixMillis,
}

impl fmt::Debug for WorkspaceAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WorkspaceAccess")
            .field("workspace_id", &self.workspace_id)
            .field("profile", &self.profile)
            .field("token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// Public half of the Runtime principal state reported through Node to Control.
/// The DPoP private key never leaves the Runtime. Possession of this access token
/// alone therefore does not authorize a request.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimePrincipalAccess {
    pub dpop_access_token: String,
    pub expires_at: UnixMillis,
    pub tenant_id: String,
    pub user_id: String,
    pub runtime_id: RuntimeId,
    pub execution_profile: String,
    pub audience: String,
    pub fencing_revision: String,
    pub authorization_revision: String,
    pub public_key_thumbprint: String,
}

/// Node-attested, low-sensitivity facts obtained from the running workload.
/// The receipt is covered by the Node heartbeat signature and never carries
/// credentials, endpoints, prompts, source code, or user-authored content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeLaunchReceipt {
    pub runtime_id: RuntimeId,
    pub node_id: NodeId,
    pub driver: RuntimeDriverKind,
    pub image_digest: String,
    pub security_profile_revision: String,
    pub network_policy_revision: String,
    pub fencing_token: u64,
    pub workload_id: String,
    pub volume_id: String,
    pub network_id: String,
    pub launched_at: UnixMillis,
}

impl fmt::Debug for RuntimePrincipalAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimePrincipalAccess")
            .field("dpop_access_token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .field("tenant_id", &self.tenant_id)
            .field("user_id", &self.user_id)
            .field("runtime_id", &self.runtime_id)
            .field("execution_profile", &self.execution_profile)
            .field("audience", &self.audience)
            .field("fencing_revision", &self.fencing_revision)
            .field("authorization_revision", &self.authorization_revision)
            .field("public_key_thumbprint", &self.public_key_thumbprint)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeObservation {
    pub runtime: Runtime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub launch_receipt: Option<RuntimeLaunchReceipt>,
    pub endpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub control_endpoint: Option<String>,
    pub access: Option<RuntimeAccess>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub control_access: Option<RuntimeAccess>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub principal_access: Option<RuntimePrincipalAccess>,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub active_runs: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub safe_checkpoint: Option<crate::SafeCheckpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceConnection {
    pub workspace_id: WorkspaceId,
    pub runtime_id: RuntimeId,
    pub node_id: NodeId,
    pub endpoint: String,
    pub access: WorkspaceAccess,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub relay: Option<crate::RelayClientProxyAccess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceConnectionApiSchema {
    pub connection: WorkspaceConnection,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum RuntimeLifecycleCommand {
    Create(CreateRuntimeCommand),
    Start(StartRuntimeCommand),
    Renew(RenewRuntimeLeaseCommand),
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StartRuntimeCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    pub identity: RuntimeIdentityBootstrap,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RenewRuntimeLeaseCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DeleteRuntimeCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct InspectRuntimeCommand {
    pub command_id: CommandId,
    pub runtime_id: RuntimeId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traceparent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeCommandResult {
    pub command_id: CommandId,
    pub runtime: Runtime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RuntimeWorkspaceStatus {
    Pending,
    Preparing,
    Ready,
    Quiesced,
    Failed,
    Deleting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeWorkspace {
    pub workspace_id: WorkspaceId,
    pub policy_revision: String,
    pub status: RuntimeWorkspaceStatus,
    pub created_at: UnixMillis,
    pub updated_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum RuntimeWorkspaceCommand {
    Ensure(EnsureRuntimeWorkspaceCommand),
    Quiesce(RuntimeWorkspaceIdentityCommand),
    Resume(RuntimeWorkspaceIdentityCommand),
    Delete(DeleteRuntimeWorkspaceCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnsureRuntimeWorkspaceCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub policy_revision: String,
    pub policy: RuntimeWorkspacePolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeWorkspaceIdentityCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeleteRuntimeWorkspaceCommand {
    pub command_id: CommandId,
    pub workspace_id: WorkspaceId,
    pub delete_data: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RuntimeWorkspaceCommandResult {
    pub command_id: CommandId,
    pub workspace: RuntimeWorkspace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeApiSchema {
    pub identity: RuntimeInstanceIdentity,
    pub command: RuntimeLifecycleCommand,
    pub response: RuntimeCommandResult,
    pub coding_agent_authentication: CodingAgentAuthentication,
    pub resolve_coding_agent_authentication: ResolveCodingAgentAuthenticationRequest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuntimeWorkspaceApiSchema {
    pub command: RuntimeWorkspaceCommand,
    pub response: RuntimeWorkspaceCommandResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_bootstrap_debug_redacts_secret() {
        let bootstrap = RuntimeIdentityBootstrap {
            identity_endpoint: "https://identity.example.test".to_owned(),
            bootstrap_id: "rtb_test".to_owned(),
            bootstrap_secret: "bootstrap-secret".to_owned(),
            audience: "praxis-runtime".to_owned(),
            execution_profile: "standard".to_owned(),
            expires_at: UnixMillis(1_700_000_000_000),
        };

        let debug = format!("{bootstrap:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("bootstrap-secret"));
    }

    #[test]
    fn runtime_principal_debug_redacts_access_token() {
        let access = RuntimePrincipalAccess {
            dpop_access_token: "runtime-token".to_owned(),
            expires_at: UnixMillis(1_700_000_000_000),
            tenant_id: "tenant-1".to_owned(),
            user_id: "user-1".to_owned(),
            runtime_id: RuntimeId("runtime-1".to_owned()),
            execution_profile: "standard".to_owned(),
            audience: "praxis-runtime".to_owned(),
            fencing_revision: "fencing-revision-1".to_owned(),
            authorization_revision: "revision-1".to_owned(),
            public_key_thumbprint: "thumbprint-1".to_owned(),
        };

        let debug = format!("{access:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("runtime-token"));
    }

    #[test]
    fn runtime_access_debug_redacts_bearer_token() {
        let access = RuntimeAccess {
            token: "runtime-access-token".to_owned(),
            expires_at: UnixMillis(1_700_000_000_000),
        };

        let debug = format!("{access:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("runtime-access-token"));
    }

    #[test]
    fn identity_bootstrap_rejects_unknown_fields() {
        let error = serde_json::from_value::<RuntimeIdentityBootstrap>(serde_json::json!({
            "identityEndpoint": "https://identity.example.test",
            "bootstrapId": "rtb_test",
            "bootstrapSecret": "bootstrap-secret",
            "audience": "praxis-runtime",
            "executionProfile": "standard",
            "expiresAt": 1_700_000_000_000_i64,
            "unexpected": true
        }))
        .unwrap_err();

        assert!(error.to_string().contains("unknown field"));
    }

    #[test]
    fn runtime_bootstrap_debug_redacts_all_bootstrap_secrets() {
        let bootstrap = RuntimeBootstrap {
            version: RUNTIME_BOOTSTRAP_VERSION,
            access_secret: "runtime-http-secret".to_owned(),
            runtime_id: RuntimeId("runtime-1".to_owned()),
            runtime_owner_key: RuntimeOwnerKey("owner-1".to_owned()),
            identity: RuntimeIdentityBootstrap {
                identity_endpoint: "https://identity.example.test".to_owned(),
                bootstrap_id: "rtb_test".to_owned(),
                bootstrap_secret: "identity-bootstrap-secret".to_owned(),
                audience: "praxis-runtime".to_owned(),
                execution_profile: "standard".to_owned(),
                expires_at: UnixMillis(1_700_000_000_000),
            },
        };

        let debug = format!("{bootstrap:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("runtime-http-secret"));
        assert!(!debug.contains("identity-bootstrap-secret"));
    }

    #[test]
    fn runtime_bootstrap_rejects_retired_enterprise_and_credential_fields() {
        let base = serde_json::json!({
            "version": RUNTIME_BOOTSTRAP_VERSION,
            "accessSecret": "runtime-http-secret",
            "runtimeId": "runtime-1",
            "runtimeOwnerKey": "owner-1",
            "identity": {
                "identityEndpoint": "https://identity.example.test",
                "bootstrapId": "rtb_test",
                "bootstrapSecret": "identity-bootstrap-secret",
                "audience": "praxis-runtime",
                "executionProfile": "standard",
                "expiresAt": 1_700_000_000_000_i64
            }
        });
        assert!(serde_json::from_value::<RuntimeBootstrap>(base.clone()).is_ok());

        for retired in [
            "workspaceId",
            "codingAgent",
            "model",
            "repository",
            "guard",
            "conversation",
            "usage",
            "codeEvents",
        ] {
            let mut value = base.clone();
            value
                .as_object_mut()
                .unwrap()
                .insert(retired.to_owned(), serde_json::json!({}));
            assert!(
                serde_json::from_value::<RuntimeBootstrap>(value)
                    .unwrap_err()
                    .to_string()
                    .contains("unknown field"),
                "{retired} must not re-enter Runtime bootstrap"
            );
        }

        let lease = serde_json::json!({
            "leaseId": "lease-1",
            "runtimeOwnerKey": "owner-1",
            "runtimeId": "runtime-1",
            "nodeId": "node-1",
            "fencingToken": 1,
            "issuedAt": 1,
            "expiresAt": 2
        });
        assert!(serde_json::from_value::<RuntimeLease>(lease.clone()).is_ok());

        let mut workspace_bound_lease = lease;
        workspace_bound_lease["workspaceId"] = serde_json::json!("workspace-1");
        assert!(serde_json::from_value::<RuntimeLease>(workspace_bound_lease).is_err());
    }

    #[test]
    fn workspace_policy_separates_external_agent_and_native_model_routes() {
        let external_agent = serde_json::json!({
            "execution": {
                "kind": "external_agent",
                "route": { "provider": "codex-acp", "mode": "auto", "model": null }
            },
            "repository": {
                "brokerOrigin": "https://git.example.test",
                "repositoryBindingId": "repository-1",
                "bindingRevision": "sha256:0123456789abcdef",
                "checkoutRevision": "main",
                "access": "read_write"
            },
            "workspaceDiskBytes": 1_000_000
        });
        assert!(serde_json::from_value::<RuntimeWorkspacePolicy>(external_agent.clone()).is_ok());

        let native_model = serde_json::json!({
            "execution": {
                "kind": "native_model",
                "route": {
                    "gatewayOrigin": "https://gateway.example.test",
                    "routeKey": "coding-primary",
                    "routeRevision": "route-1",
                    "invocationProtocol": "open_ai_responses",
                    "capabilities": ["tool_calling", "vision"],
                    "mode": "approve"
                }
            },
            "repository": null,
            "workspaceDiskBytes": 1_000_000
        });
        assert!(serde_json::from_value::<RuntimeWorkspacePolicy>(native_model.clone()).is_ok());

        let mut native_secret = native_model;
        native_secret["execution"]["route"]["credential"] = serde_json::json!("forbidden");
        assert!(serde_json::from_value::<RuntimeWorkspacePolicy>(native_secret).is_err());

        for forbidden in [
            "cloneUrl",
            "upstreamUrl",
            "credentialSecretId",
            "providerToken",
        ] {
            let mut repository_credential = external_agent.clone();
            repository_credential["repository"][forbidden] = serde_json::json!("forbidden");
            assert!(
                serde_json::from_value::<RuntimeWorkspacePolicy>(repository_credential).is_err(),
                "{forbidden} must not enter a Runtime repository route"
            );
        }
    }
}
