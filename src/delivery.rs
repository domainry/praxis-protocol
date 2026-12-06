use crate::{RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

pub const DELIVERY_EVIDENCE_CONTRACT_VERSION: &str = "domainry-code-delivery-evidence-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidenceRequest {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub expected_run_id: RunId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum DeliveryEvidenceRunStatus {
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum DeliveryEvidenceVerificationStatus {
    Verified,
    NotVerified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidenceRepository {
    pub branch: Option<String>,
    pub head: Option<String>,
    pub clean: bool,
    pub observed_change_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidencePullRequest {
    pub number: u64,
    pub title: String,
    pub state: String,
    pub url: String,
    pub is_draft: bool,
    pub head_ref_name: String,
    pub base_ref_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidencePullRequestStatus {
    pub verification_status: DeliveryEvidenceVerificationStatus,
    pub provider: String,
    pub pull_request: Option<DeliveryEvidencePullRequest>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidenceCheck {
    pub verification_status: DeliveryEvidenceVerificationStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidence {
    pub contract_version: String,
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub run_id: RunId,
    pub run_status: DeliveryEvidenceRunStatus,
    pub observed_at: UnixMillis,
    pub repository: DeliveryEvidenceRepository,
    pub pull_request: DeliveryEvidencePullRequestStatus,
    pub tests: DeliveryEvidenceCheck,
    pub deployment: DeliveryEvidenceCheck,
    pub release: DeliveryEvidenceCheck,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeliveryEvidenceApiSchema {
    pub request: DeliveryEvidenceRequest,
    pub response: DeliveryEvidence,
}
