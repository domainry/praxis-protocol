use crate::{CommandId, NodeId, RuntimeId, UnixMillis};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelayRouteScope {
    pub tenant_id: String,
    pub user_id: String,
    pub runtime_id: RuntimeId,
    pub node_id: NodeId,
    pub route_id: String,
    pub authorization_revision: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelayNodeTunnelAccess {
    pub endpoint: String,
    pub connection_ticket: String,
    pub expires_at: UnixMillis,
    pub scope: RelayRouteScope,
}

impl fmt::Debug for RelayNodeTunnelAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RelayNodeTunnelAccess")
            .field("endpoint", &self.endpoint)
            .field("connection_ticket", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .field("scope", &self.scope)
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelayClientProxyAccess {
    pub endpoint: String,
    pub connection_ticket: String,
    pub frame_key: String,
    pub expires_at: UnixMillis,
    pub scope: RelayRouteScope,
}

impl fmt::Debug for RelayClientProxyAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RelayClientProxyAccess")
            .field("endpoint", &self.endpoint)
            .field("connection_ticket", &"[redacted]")
            .field("frame_key", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .field("scope", &self.scope)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConnectRelayCommand {
    pub command_id: CommandId,
    pub access: RelayNodeTunnelAccess,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DisconnectRelayCommand {
    pub command_id: CommandId,
    pub scope: RelayRouteScope,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "message", content = "data", rename_all = "snake_case")]
pub enum RelayTunnelMessage {
    HttpRequest {
        request_id: String,
        runtime_id: RuntimeId,
        payload: String,
    },
    HttpResponseStart {
        request_id: String,
        payload: String,
    },
    HttpResponseChunk {
        request_id: String,
        sequence: u64,
        payload: String,
    },
    HttpResponseEnd {
        request_id: String,
    },
    HttpResponseError {
        request_id: String,
        reason: String,
    },
    HttpCancel {
        request_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(tag = "frame", content = "data", rename_all = "snake_case")]
pub enum RelayHttpStreamFrame {
    Start { payload: String },
    Chunk { sequence: u64, payload: String },
    End,
    Error { reason: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RelayApiSchema {
    pub node_tunnel_access: RelayNodeTunnelAccess,
    pub client_proxy_access: RelayClientProxyAccess,
    pub connect_command: ConnectRelayCommand,
    pub disconnect_command: DisconnectRelayCommand,
    pub tunnel: RelayTunnelMessage,
    pub http_stream: RelayHttpStreamFrame,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> RelayRouteScope {
        RelayRouteScope {
            tenant_id: "tenant-a".to_owned(),
            user_id: "user-a".to_owned(),
            runtime_id: RuntimeId("runtime-a".to_owned()),
            node_id: NodeId("node-a".to_owned()),
            route_id: "route-a".to_owned(),
            authorization_revision: "revision-a".to_owned(),
        }
    }

    #[test]
    fn relay_access_debug_redacts_connection_tickets() {
        let node = RelayNodeTunnelAccess {
            endpoint: "wss://relay.example.com/node".to_owned(),
            connection_ticket: "node-secret-ticket".to_owned(),
            expires_at: UnixMillis(1_800_000_000_000),
            scope: scope(),
        };
        let client = RelayClientProxyAccess {
            endpoint: "https://relay.example.com/client".to_owned(),
            connection_ticket: "client-secret-ticket".to_owned(),
            frame_key: "client-secret-frame-key".to_owned(),
            expires_at: UnixMillis(1_800_000_000_000),
            scope: scope(),
        };
        assert!(!format!("{node:?}").contains("node-secret-ticket"));
        assert!(!format!("{client:?}").contains("client-secret-ticket"));
        assert!(!format!("{client:?}").contains("client-secret-frame-key"));
    }

    #[test]
    fn relay_access_rejects_unknown_fields() {
        let value = serde_json::json!({
            "endpoint": "https://relay.example.com/client",
            "connectionTicket": "ticket",
            "frameKey": "frame-key",
            "expiresAt": 1_800_000_000_000_i64,
            "scope": {
                "tenantId": "tenant-a",
                "userId": "user-a",
                "runtimeId": "runtime-a",
                "nodeId": "node-a",
                "routeId": "route-a",
                "authorizationRevision": "revision-a"
            },
            "unexpected": true
        });
        assert!(serde_json::from_value::<RelayClientProxyAccess>(value).is_err());
    }
}
