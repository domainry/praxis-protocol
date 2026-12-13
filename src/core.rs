use serde::{Deserialize, Serialize};

macro_rules! string_id {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
        #[serde(transparent)]
        pub struct $name(pub String);
    };
}

string_id!(
    WorkspaceId,
    "Stable identity of a logical code workspace inside a user Runtime."
);
string_id!(
    RuntimeOwnerKey,
    "Opaque stable identity of one tenant/user/execution-profile Runtime owner."
);
string_id!(NodeId, "Stable identity of a node daemon installation.");
string_id!(
    RuntimeId,
    "Identity of one disposable user Runtime instance."
);
string_id!(
    SessionId,
    "Identity of an Agent conversation inside a Workspace."
);
string_id!(RunId, "Identity of a durable Agent execution.");
string_id!(ApprovalId, "Identity of a multi-device approval request.");
string_id!(
    SnapshotId,
    "Identity of an immutable Runtime owner volume snapshot."
);
string_id!(
    MigrationId,
    "Identity of a Runtime owner migration attempt."
);
string_id!(CommandId, "Idempotency identity of a lifecycle command.");
string_id!(LeaseId, "Identity of a Runtime writer lease.");
string_id!(DeviceId, "Identity of a user device.");
string_id!(EventId, "Globally unique identity of an event.");
string_id!(MessageId, "Stable identity of one user or Agent message.");
string_id!(
    UsageObservationId,
    "Idempotency identity of one External Agent usage observation."
);
string_id!(
    RepositoryBindingId,
    "Identity of a Control-owned repository binding."
);
string_id!(
    GitProviderConnectionId,
    "Identity of a Control-owned Git provider connection."
);
string_id!(
    EnvironmentBlueprintId,
    "Stable identity of a versioned environment blueprint."
);
string_id!(
    EnvironmentId,
    "Identity of an enterprise development environment."
);

/// Monotonic sequence within one Workspace event log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(transparent)]
pub struct EventSequence(pub u64);

/// Monotonic sequence within one Workspace External Agent usage observation log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(transparent)]
pub struct UsageObservationSequence(pub u64);

/// Milliseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(transparent)]
pub struct UnixMillis(pub i64);

/// Semantic version negotiated by protocol peers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

/// Common rejection returned for commands which cannot be accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct CommandRejection {
    pub command_id: CommandId,
    pub code: RejectionCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RejectionCode {
    InvalidState,
    StaleLease,
    AlreadyHandled,
    NotFound,
    Unsupported,
    Conflict,
}
