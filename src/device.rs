use crate::{ResolveApprovalCommand, UnixMillis, WorkspaceId};
use serde::{Deserialize, Serialize};

const TRUSTED_APPROVAL_CONTEXT: &str = "praxis-trusted-approval-v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceAuthentication {
    pub issued_at: UnixMillis,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedApprovalRequest {
    pub workspace_id: WorkspaceId,
    pub command: ResolveApprovalCommand,
    pub authentication: DeviceAuthentication,
}

pub fn trusted_approval_signing_payload(
    workspace_id: &WorkspaceId,
    command: &ResolveApprovalCommand,
    issued_at: UnixMillis,
) -> serde_json::Result<Vec<u8>> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ApprovalProof<'a> {
        workspace_id: &'a WorkspaceId,
        command: &'a ResolveApprovalCommand,
    }

    signing_payload(
        &ApprovalProof {
            workspace_id,
            command,
        },
        TRUSTED_APPROVAL_CONTEXT,
        issued_at,
    )
}

fn signing_payload<T: Serialize>(
    value: &T,
    context: &str,
    issued_at: UnixMillis,
) -> serde_json::Result<Vec<u8>> {
    let mut payload = serde_json::to_vec(value)?;
    payload.extend_from_slice(b"\n");
    payload.extend_from_slice(context.as_bytes());
    payload.extend_from_slice(b"\n");
    payload.extend_from_slice(issued_at.0.to_string().as_bytes());
    Ok(payload)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceApiSchema {
    pub trusted_approval_request: TrustedApprovalRequest,
}
