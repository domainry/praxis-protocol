use crate::{DeviceId, UnixMillis};
use serde::{Deserialize, Serialize};

pub const CONTROL_PRINCIPAL_CONTEXT_VERSION: &str = "domainry-control-principal-v2";
pub const CONTROL_PRINCIPAL_HEADER: &str = "x-domainry-user-context";
pub const CONTROL_PRINCIPAL_AUDIENCE: &str = "domainry-code-control";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ControlDataScope {
    All,
    Owner,
    Org,
    OrgChild,
    TargetOrg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ControlDeviceTrust {
    Registered,
    Trusted,
    Restricted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlDeviceAssertion {
    pub device_id: DeviceId,
    pub platform: String,
    pub trust: ControlDeviceTrust,
    pub key_fingerprint: String,
    pub public_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ControlServiceSource {
    Runtime,
    Agent,
    Automation,
    Integration,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlServiceAssertion {
    pub subject_id: String,
    pub source: ControlServiceSource,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlPermissionGrant {
    pub permission: String,
    pub data_scopes: Vec<ControlDataScope>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ControlPrincipalContext {
    pub contract_version: String,
    pub issuer: String,
    pub audience: String,
    pub tenant_id: String,
    pub user_id: String,
    pub role_key: String,
    pub authorization_revision: String,
    pub organization_id: String,
    pub organization_scope_ids: Vec<String>,
    pub capabilities: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub device: Option<ControlDeviceAssertion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", schemars(default))]
    pub service: Option<ControlServiceAssertion>,
    pub grant: ControlPermissionGrant,
    pub request_id: String,
    pub request_method: String,
    pub request_target: String,
    pub issued_at: UnixMillis,
    pub expires_at: UnixMillis,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ControlPrincipalApiSchema {
    pub principal: ControlPrincipalContext,
}
