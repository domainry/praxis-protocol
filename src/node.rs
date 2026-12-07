use crate::{
    CommandId, NodeId, ProtocolVersion, RuntimeLease, RuntimeLifecycleCommand, RuntimeObservation,
    Snapshot, UnixMillis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum OperatingSystem {
    Macos,
    Linux,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum CpuArchitecture {
    Aarch64,
    X86_64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    Online,
    Busy,
    Sleeping,
    Offline,
}

/// Deployment-specific placement data without changing the common capability model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum NodePlacement {
    Local {
        requires_user_session: bool,
    },
    Cloud {
        provider: String,
        region: String,
        availability_zone: Option<String>,
    },
    Enterprise {
        site_id: String,
        network_zone: String,
        air_gapped: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeResources {
    pub cpu_total_millis: u64,
    pub cpu_available_millis: u64,
    pub memory_total_bytes: u64,
    pub memory_available_bytes: u64,
    pub disk_total_bytes: u64,
    pub disk_available_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeCapabilities {
    pub operating_system: OperatingSystem,
    pub architecture: CpuArchitecture,
    pub runtime_drivers: Vec<crate::RuntimeDriverKind>,
    pub resources: NodeResources,
    pub max_active_runtimes: u32,
    pub supports_persistent_volumes: bool,
    pub supports_snapshots: bool,
    pub supports_migration_source: bool,
    pub supports_migration_target: bool,
    pub supports_direct_connection: bool,
    pub supports_encrypted_relay: bool,
    pub labels: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeAuthentication {
    pub issued_at: UnixMillis,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeEnrollmentAuthentication {
    pub issued_at: UnixMillis,
    pub mac: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RegisterNodeRequest {
    pub node_id: NodeId,
    pub display_name: String,
    pub public_key: String,
    pub placement: NodePlacement,
    pub capabilities: NodeCapabilities,
    pub protocol_version: ProtocolVersion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub authentication: Option<NodeAuthentication>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub enrollment: Option<NodeEnrollmentAuthentication>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RegisterNodeResponse {
    pub node_id: NodeId,
    pub heartbeat_interval_seconds: u32,
    pub accepted_protocol_version: ProtocolVersion,
    pub registered_at: UnixMillis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub relay: Option<crate::RelayAccess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeHeartbeatRequest {
    pub node_id: NodeId,
    pub sequence: u64,
    pub status: NodeStatus,
    pub capabilities: NodeCapabilities,
    pub active_leases: Vec<RuntimeLease>,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub observed_runtimes: Vec<RuntimeObservation>,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub observed_snapshots: Vec<Snapshot>,
    pub sent_at: UnixMillis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub authentication: Option<NodeAuthentication>,
}

pub fn register_node_signing_payload(
    request: &RegisterNodeRequest,
    issued_at: UnixMillis,
) -> serde_json::Result<Vec<u8>> {
    let mut unsigned = request.clone();
    unsigned.authentication = None;
    signing_payload(&unsigned, issued_at)
}

pub fn register_node_enrollment_payload(
    request: &RegisterNodeRequest,
    issued_at: UnixMillis,
) -> serde_json::Result<Vec<u8>> {
    let mut unsigned = request.clone();
    unsigned.authentication = None;
    unsigned.enrollment = None;
    let mut payload = serde_json::to_vec(&unsigned)?;
    payload.extend_from_slice(b"\ndomainry-node-enrollment-v1\n");
    payload.extend_from_slice(issued_at.0.to_string().as_bytes());
    Ok(payload)
}

pub fn node_heartbeat_signing_payload(
    request: &NodeHeartbeatRequest,
    issued_at: UnixMillis,
) -> serde_json::Result<Vec<u8>> {
    let mut unsigned = request.clone();
    unsigned.authentication = None;
    signing_payload(&unsigned, issued_at)
}

fn signing_payload<T: Serialize>(value: &T, issued_at: UnixMillis) -> serde_json::Result<Vec<u8>> {
    let mut payload = serde_json::to_vec(value)?;
    payload.extend_from_slice(b"\ndomainry-node-proof-v1\n");
    payload.extend_from_slice(issued_at.0.to_string().as_bytes());
    Ok(payload)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeHeartbeatResponse {
    pub acknowledged_sequence: u64,
    pub acknowledged_at: UnixMillis,
    pub commands: Vec<NodeCommand>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub relay: Option<crate::RelayAccess>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeSummary {
    pub node_id: NodeId,
    pub display_name: String,
    pub placement: NodePlacement,
    pub status: NodeStatus,
    pub capabilities: crate::NodeCapabilities,
    pub last_seen_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeList {
    pub items: Vec<NodeSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeDirectoryApiSchema {
    pub list: NodeList,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "command", content = "params", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)]
pub enum NodeCommand {
    Runtime(RuntimeLifecycleCommand),
    Snapshot(crate::SnapshotCommand),
    Migration(crate::MigrationCommand),
    RevokeLease(RevokeLeaseCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RevokeLeaseCommand {
    pub command_id: CommandId,
    pub lease: RuntimeLease,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeApiSchema {
    pub registration_request: RegisterNodeRequest,
    pub registration_response: RegisterNodeResponse,
    pub heartbeat_request: NodeHeartbeatRequest,
    pub heartbeat_response: NodeHeartbeatResponse,
}
