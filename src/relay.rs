use crate::{NodeId, RuntimeId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RelayAudience {
    Node,
    Client,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RelayTicketClaims {
    pub audience: RelayAudience,
    pub node_id: NodeId,
    pub workspace_id: Option<WorkspaceId>,
    pub runtime_id: Option<RuntimeId>,
    pub expires_at: UnixMillis,
    pub nonce: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RelayAccess {
    pub endpoint: String,
    pub ticket: String,
    pub expires_at: UnixMillis,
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
#[serde(rename_all = "camelCase")]
pub struct RelayApiSchema {
    pub ticket: RelayTicketClaims,
    pub access: RelayAccess,
    pub tunnel: RelayTunnelMessage,
    pub http_stream: RelayHttpStreamFrame,
}
