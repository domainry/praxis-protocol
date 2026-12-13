use crate::{
    CommandId, NodeId, ProtocolVersion, RuntimeLease, RuntimeLifecycleCommand, RuntimeObservation,
    Snapshot, UnixMillis,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CONTROL_COMMAND_TRUST_BUNDLE_VERSION: &str = "praxis-control-command-trust-bundle-v1";
pub const CONTROL_COMMAND_ISSUER: &str = "praxis-control";
pub const CONTROL_COMMAND_AUDIENCE: &str = "praxis-node";
const CONTROL_COMMAND_SIGNATURE_DOMAIN: &str = "praxis-control-node-command-v1";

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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeAuthentication {
    pub issued_at: UnixMillis,
    pub signature: String,
}

impl std::fmt::Debug for NodeAuthentication {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NodeAuthentication")
            .field("issued_at", &self.issued_at)
            .field("signature", &"[redacted]")
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeEnrollmentAuthentication {
    pub issued_at: UnixMillis,
    pub mac: String,
}

impl std::fmt::Debug for NodeEnrollmentAuthentication {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NodeEnrollmentAuthentication")
            .field("issued_at", &self.issued_at)
            .field("mac", &"[redacted]")
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlCommandAuthentication {
    pub key_id: String,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
    pub signature: String,
}

impl std::fmt::Debug for ControlCommandAuthentication {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ControlCommandAuthentication")
            .field("key_id", &self.key_id)
            .field("issued_at", &self.issued_at)
            .field("expires_at", &self.expires_at)
            .field("signature", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlCommandTrustKey {
    pub key_id: String,
    pub algorithm: String,
    pub public_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlCommandTrustBundle {
    pub contract_version: String,
    pub issuer: String,
    pub audience: String,
    pub keys: Vec<ControlCommandTrustKey>,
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
    payload.extend_from_slice(b"\npraxis-node-enrollment-v1\n");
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
    payload.extend_from_slice(b"\npraxis-node-proof-v1\n");
    payload.extend_from_slice(issued_at.0.to_string().as_bytes());
    Ok(payload)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NodeHeartbeatResponse {
    pub acknowledged_sequence: u64,
    pub acknowledged_at: UnixMillis,
    pub commands: Vec<NodeCommand>,
    pub authentication: ControlCommandAuthentication,
}

pub fn node_heartbeat_response_signing_payload(
    node_id: &NodeId,
    response: &NodeHeartbeatResponse,
) -> serde_json::Result<Vec<u8>> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct SigningPayload<'a> {
        key_id: &'a str,
        issued_at: UnixMillis,
        expires_at: UnixMillis,
        node_id: &'a NodeId,
        acknowledged_sequence: u64,
        acknowledged_at: UnixMillis,
        commands: &'a [NodeCommand],
    }

    let mut payload = serde_json::to_vec(&SigningPayload {
        key_id: &response.authentication.key_id,
        issued_at: response.authentication.issued_at,
        expires_at: response.authentication.expires_at,
        node_id,
        acknowledged_sequence: response.acknowledged_sequence,
        acknowledged_at: response.acknowledged_at,
        commands: &response.commands,
    })?;
    payload.extend_from_slice(b"\n");
    payload.extend_from_slice(CONTROL_COMMAND_SIGNATURE_DOMAIN.as_bytes());
    Ok(payload)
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
    ConnectRelay(crate::ConnectRelayCommand),
    DisconnectRelay(crate::DisconnectRelayCommand),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_command_payload_binds_node_sequence_lifetime_and_commands() {
        let response = NodeHeartbeatResponse {
            acknowledged_sequence: 7,
            acknowledged_at: UnixMillis(1_001),
            commands: Vec::new(),
            authentication: ControlCommandAuthentication {
                key_id: "control-key-1".to_string(),
                issued_at: UnixMillis(1_000),
                expires_at: UnixMillis(31_000),
                signature: "secret-signature".to_string(),
            },
        };

        let payload =
            node_heartbeat_response_signing_payload(&NodeId("node-a".to_string()), &response)
                .expect("serialize signing payload");
        assert_eq!(
            String::from_utf8(payload).expect("payload is UTF-8"),
            "{\"keyId\":\"control-key-1\",\"issuedAt\":1000,\"expiresAt\":31000,\"nodeId\":\"node-a\",\"acknowledgedSequence\":7,\"acknowledgedAt\":1001,\"commands\":[]}\npraxis-control-node-command-v1"
        );
        assert!(!format!("{response:?}").contains("secret-signature"));
    }

    #[test]
    fn node_authentication_debug_redacts_proofs() {
        let authentication = NodeAuthentication {
            issued_at: UnixMillis(1_000),
            signature: "node-signature".to_string(),
        };
        let enrollment = NodeEnrollmentAuthentication {
            issued_at: UnixMillis(1_000),
            mac: "enrollment-mac".to_string(),
        };

        let debug = format!("{authentication:?} {enrollment:?}");
        assert!(debug.contains("[redacted]"));
        assert!(!debug.contains("node-signature"));
        assert!(!debug.contains("enrollment-mac"));
    }
}
