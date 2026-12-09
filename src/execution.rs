use crate::{RunId, SessionId, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

pub const EXECUTION_EVIDENCE_CONTRACT_VERSION: &str = "praxis-code-execution-evidence-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutionEvidenceRequest {
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub expected_run_id: RunId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ExecutionRunStatus {
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutionRepositoryFact {
    pub branch: Option<String>,
    pub head: Option<String>,
    pub clean: bool,
    pub observed_change_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutionPullRequestFact {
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
pub struct ExecutionPullRequestObservation {
    pub provider: String,
    pub pull_request: Option<ExecutionPullRequestFact>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutionEvidence {
    pub contract_version: String,
    pub workspace_id: WorkspaceId,
    pub session_id: SessionId,
    pub run_id: RunId,
    pub run_status: ExecutionRunStatus,
    pub observed_at: UnixMillis,
    pub repository: ExecutionRepositoryFact,
    pub pull_request: ExecutionPullRequestObservation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutionEvidenceApiSchema {
    pub request: ExecutionEvidenceRequest,
    pub response: ExecutionEvidence,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn evidence() -> serde_json::Value {
        json!({
            "contractVersion": EXECUTION_EVIDENCE_CONTRACT_VERSION,
            "workspaceId": "workspace-1",
            "sessionId": "session-1",
            "runId": "run-1",
            "runStatus": "completed",
            "observedAt": 1_700_000_000_000_i64,
            "repository": {
                "branch": "main",
                "head": "0123456789abcdef",
                "clean": true,
                "observedChangeCount": 0
            },
            "pullRequest": {
                "provider": "github",
                "pullRequest": null
            }
        })
    }

    #[test]
    fn evidence_contains_only_observed_execution_facts() {
        let parsed: ExecutionEvidence = serde_json::from_value(evidence()).unwrap();
        assert_eq!(parsed.run_status, ExecutionRunStatus::Completed);
        assert!(parsed.pull_request.pull_request.is_none());
    }

    #[test]
    fn evidence_rejects_retired_delivery_decisions() {
        for field in ["tests", "deployment", "release"] {
            let mut value = evidence();
            value[field] = json!({ "verificationStatus": "not_verified" });
            assert!(serde_json::from_value::<ExecutionEvidence>(value).is_err());
        }

        let mut value = evidence();
        value["pullRequest"]["verificationStatus"] = json!("verified");
        assert!(serde_json::from_value::<ExecutionEvidence>(value).is_err());
    }
}
