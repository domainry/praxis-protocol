use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MANAGEMENT_ENDPOINT_SECURITY_CONTRACT_VERSION: &str =
    "praxis-management-endpoint-security-v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementEndpointKind {
    Read,
    Write,
    Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "UPPERCASE")]
pub enum ManagementHttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementCredentialMode {
    BearerOnly,
    CookieSession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementCorsMode {
    Disabled,
    ExactOrigins,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementCsrfMode {
    NotApplicableBearerOnly,
    SessionBoundToken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementIdempotencyMode {
    NotApplicable,
    Required,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum ManagementContentKind {
    OpaqueId,
    Enum,
    PlainText,
    Url,
    Markdown,
    RichText,
    Code,
    Template,
    Query,
    Secret,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementPermission {
    pub resource: String,
    pub action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementAssurancePolicy {
    pub minimum_acr: String,
    pub required_amr: Vec<String>,
    pub reauthorization_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementCorsPolicy {
    pub mode: ManagementCorsMode,
    pub allow_credentials: bool,
    pub allowed_origins: Vec<String>,
    pub require_origin: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementFieldPolicy {
    pub json_pointer: String,
    pub kind: ManagementContentKind,
    pub required: bool,
    pub minimum_bytes: u64,
    pub maximum_bytes: u64,
    pub allowed_values: Vec<String>,
    pub allowed_schemes: Vec<String>,
    pub allowed_origins: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementBodyPolicy {
    pub maximum_bytes: u64,
    pub content_type: Option<String>,
    pub strict_json: bool,
    pub dto_policy_id: String,
    pub fields: Vec<ManagementFieldPolicy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementRateLimitPolicy {
    pub maximum_requests: u64,
    pub window_seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementAuditPolicy {
    pub success_event: String,
    pub rejection_event: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementEndpointSecurityPolicy {
    pub contract_version: String,
    pub id: String,
    pub kind: ManagementEndpointKind,
    pub method: ManagementHttpMethod,
    pub path_pattern: String,
    pub audience: String,
    pub exact_permission: ManagementPermission,
    pub assurance: ManagementAssurancePolicy,
    pub credential_mode: ManagementCredentialMode,
    pub cors: ManagementCorsPolicy,
    pub csrf: ManagementCsrfMode,
    pub csrf_header_name: Option<String>,
    pub allowed_query_parameters: Vec<String>,
    pub body: ManagementBodyPolicy,
    pub idempotency: ManagementIdempotencyMode,
    pub expected_version_required: bool,
    pub rate_limit: ManagementRateLimitPolicy,
    pub audit: ManagementAuditPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema, ts_rs::TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManagementSecurityApiSchema {
    pub policies: Vec<ManagementEndpointSecurityPolicy>,
}

impl ManagementSecurityApiSchema {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.policies.is_empty() {
            return Err("management security policy registry is empty");
        }
        let mut identifiers = BTreeSet::new();
        let mut routes = BTreeSet::new();
        for policy in &self.policies {
            policy.validate()?;
            if !identifiers.insert(policy.id.as_str()) {
                return Err("management endpoint policy identifier is duplicated");
            }
            if !routes.insert((policy.method, policy.path_pattern.as_str())) {
                return Err("management endpoint route policy is duplicated");
            }
        }
        Ok(())
    }
}

impl ManagementEndpointSecurityPolicy {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.contract_version != MANAGEMENT_ENDPOINT_SECURITY_CONTRACT_VERSION
            || !valid_identifier(&self.id, 160)
            || !valid_identifier(&self.audience, 160)
            || !valid_identifier(&self.exact_permission.resource, 160)
            || !valid_identifier(&self.exact_permission.action, 160)
            || !valid_identifier(&self.audit.success_event, 160)
            || !valid_identifier(&self.audit.rejection_event, 160)
            || !valid_path_pattern(&self.path_pattern)
        {
            return Err("management endpoint identity is invalid");
        }
        if self.rate_limit.maximum_requests == 0
            || self.rate_limit.window_seconds == 0
            || self.rate_limit.window_seconds > 3600
        {
            return Err("management endpoint rate limit is invalid");
        }
        self.validate_assurance()?;
        self.validate_browser_security()?;
        self.validate_method()?;
        self.validate_body()?;
        Ok(())
    }

    fn validate_assurance(&self) -> Result<(), &'static str> {
        if !valid_identifier(&self.assurance.minimum_acr, 200)
            || self.assurance.required_amr.len() > 16
            || !unique_valid_values(&self.assurance.required_amr, 80)
        {
            return Err("management endpoint assurance is invalid");
        }
        Ok(())
    }

    fn validate_browser_security(&self) -> Result<(), &'static str> {
        match self.cors.mode {
            ManagementCorsMode::Disabled
                if self.cors.allowed_origins.is_empty() && !self.cors.require_origin => {}
            ManagementCorsMode::ExactOrigins
                if !self.cors.allowed_origins.is_empty()
                    && unique_valid_origins(&self.cors.allowed_origins) => {}
            _ => return Err("management CORS policy is invalid"),
        }
        match self.credential_mode {
            ManagementCredentialMode::BearerOnly => {
                if self.csrf != ManagementCsrfMode::NotApplicableBearerOnly
                    || self.csrf_header_name.is_some()
                    || self.cors.allow_credentials
                {
                    return Err("bearer management security policy is invalid");
                }
            }
            ManagementCredentialMode::CookieSession => {
                if self.csrf != ManagementCsrfMode::SessionBoundToken
                    || self
                        .csrf_header_name
                        .as_deref()
                        .is_none_or(|value| !valid_http_header_name(value))
                    || !self.cors.allow_credentials
                    || self.cors.mode != ManagementCorsMode::ExactOrigins
                    || !self.cors.require_origin
                {
                    return Err("cookie management security policy is invalid");
                }
            }
        }
        Ok(())
    }

    fn validate_method(&self) -> Result<(), &'static str> {
        let read = self.method == ManagementHttpMethod::Get;
        match self.kind {
            ManagementEndpointKind::Read if read => {}
            ManagementEndpointKind::Write | ManagementEndpointKind::Action if !read => {}
            _ => return Err("management endpoint kind and method disagree"),
        }
        if read {
            if self.idempotency != ManagementIdempotencyMode::NotApplicable
                || self.expected_version_required
            {
                return Err("management read mutation policy is invalid");
            }
        } else if self.idempotency != ManagementIdempotencyMode::Required {
            return Err("management mutation idempotency is required");
        }
        if self.allowed_query_parameters.len() > 64
            || !unique_query_parameters(&self.allowed_query_parameters)
            || !read && !self.allowed_query_parameters.is_empty()
        {
            return Err("management endpoint query policy is invalid");
        }
        Ok(())
    }

    fn validate_body(&self) -> Result<(), &'static str> {
        let body = &self.body;
        if !valid_identifier(&body.dto_policy_id, 160) || body.maximum_bytes > 16 << 20 {
            return Err("management body policy is invalid");
        }
        match (&body.content_type, body.maximum_bytes) {
            (None, 0) if !body.strict_json && body.fields.is_empty() => return Ok(()),
            (Some(content_type), maximum)
                if maximum > 0 && content_type == "application/json" && body.strict_json => {}
            _ => return Err("management body content policy is invalid"),
        }
        let mut paths = BTreeSet::new();
        for field in &body.fields {
            if !paths.insert(field.json_pointer.as_str()) || !valid_field(field) {
                return Err("management DTO field policy is invalid");
            }
        }
        Ok(())
    }
}

fn valid_field(field: &ManagementFieldPolicy) -> bool {
    if !valid_json_pointer_pattern(&field.json_pointer)
        || field.json_pointer.len() > 320
        || field.json_pointer.chars().any(char::is_control)
        || field.maximum_bytes == 0
        || field.minimum_bytes > field.maximum_bytes
        || field.maximum_bytes > 16 << 20
        || !unique_plain_values(&field.allowed_values, 256, 512)
        || !unique_plain_values(&field.allowed_schemes, 16, 32)
        || !unique_plain_values(&field.allowed_origins, 64, 512)
    {
        return false;
    }
    match field.kind {
        ManagementContentKind::Enum => {
            !field.allowed_values.is_empty()
                && field.allowed_schemes.is_empty()
                && field.allowed_origins.is_empty()
        }
        ManagementContentKind::Url => {
            field.allowed_values.is_empty()
                && unique_url_schemes(&field.allowed_schemes)
                && (!field.allowed_schemes.iter().any(|value| value == "http")
                    || !field.allowed_origins.is_empty())
                && (field.allowed_origins.is_empty()
                    || unique_valid_origins(&field.allowed_origins))
        }
        _ => {
            field.allowed_values.is_empty()
                && field.allowed_schemes.is_empty()
                && field.allowed_origins.is_empty()
        }
    }
}

fn valid_json_pointer_pattern(value: &str) -> bool {
    if !value.starts_with('/') || value.ends_with('/') || value.contains("//") {
        return false;
    }
    let tokens = value[1..].split('/').collect::<Vec<_>>();
    tokens.iter().enumerate().all(|(index, token)| {
        if *token == "**" {
            return index + 1 == tokens.len();
        }
        if *token == "*" {
            return true;
        }
        if token.is_empty() || token.chars().any(char::is_control) {
            return false;
        }
        let mut characters = token.chars();
        while let Some(character) = characters.next() {
            if character == '~' && !matches!(characters.next(), Some('0' | '1')) {
                return false;
            }
        }
        true
    })
}

fn valid_identifier(value: &str, maximum: usize) -> bool {
    let bytes = value.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= maximum
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(*byte, b'.' | b'_' | b':' | b'-'))
}

fn unique_query_parameters(values: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    values.iter().all(|value| {
        !value.is_empty()
            && value.len() <= 80
            && value
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
            && seen.insert(value.as_str())
    })
}

fn valid_http_header_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'!' | b'#'
                        ..=b'\'' | b'*' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
                )
        })
}

fn valid_path_pattern(value: &str) -> bool {
    value.starts_with("/api/")
        && value.len() <= 512
        && !value.contains(['?', '#'])
        && !value.contains("//")
        && !value.chars().any(char::is_control)
        && value.split('/').skip(1).all(|segment| {
            if let Some(parameter) = segment
                .strip_prefix('{')
                .and_then(|value| value.strip_suffix('}'))
            {
                return !parameter.is_empty()
                    && parameter
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
            }
            !segment.is_empty()
                && !segment.contains(['{', '}'])
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
}

fn unique_valid_values(values: &[String], maximum: usize) -> bool {
    let mut seen = BTreeSet::new();
    values
        .iter()
        .all(|value| valid_identifier(value, maximum) && seen.insert(value.as_str()))
}

fn unique_valid_origins(values: &[String]) -> bool {
    if values.len() > 64 {
        return false;
    }
    let mut seen = BTreeSet::new();
    values
        .iter()
        .all(|value| valid_origin(value) && seen.insert(value.as_str()))
}

fn valid_origin(value: &str) -> bool {
    if value.len() > 512 || !value.is_ascii() || value.chars().any(char::is_control) {
        return false;
    }
    let Some((scheme, authority)) = value.split_once("://") else {
        return false;
    };
    if !matches!(scheme, "http" | "https")
        || authority.is_empty()
        || authority.contains(['/', '?', '#', '@'])
    {
        return false;
    }
    if let Some(ipv6) = authority.strip_prefix('[') {
        let Some((address, suffix)) = ipv6.split_once(']') else {
            return false;
        };
        return !address.is_empty()
            && address
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() || matches!(byte, b':' | b'.'))
            && valid_origin_port(suffix)
            && (scheme == "https" || address == "::1");
    }
    let (host, valid_port) = authority
        .rsplit_once(':')
        .map_or((authority, true), |(host, port)| {
            (host, valid_port_number(port))
        });
    !host.is_empty()
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && !host.contains("..")
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        && valid_port
        && (scheme == "https" || matches!(host, "localhost" | "127.0.0.1"))
}

fn unique_url_schemes(values: &[String]) -> bool {
    !values.is_empty()
        && values.len() <= 2
        && values
            .iter()
            .all(|value| matches!(value.as_str(), "https" | "http"))
        && values.iter().collect::<BTreeSet<_>>().len() == values.len()
}

fn valid_origin_port(value: &str) -> bool {
    value.is_empty() || value.strip_prefix(':').is_some_and(valid_port_number)
}

fn valid_port_number(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u16>().is_ok_and(|port| port > 0)
}

fn unique_plain_values(values: &[String], maximum_items: usize, maximum_bytes: usize) -> bool {
    if values.len() > maximum_items {
        return false;
    }
    let mut seen = BTreeSet::new();
    values.iter().all(|value| {
        !value.is_empty()
            && value.len() <= maximum_bytes
            && !value.chars().any(char::is_control)
            && seen.insert(value.as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    fn policy() -> ManagementEndpointSecurityPolicy {
        ManagementEndpointSecurityPolicy {
            contract_version: MANAGEMENT_ENDPOINT_SECURITY_CONTRACT_VERSION.to_owned(),
            id: "secret.tenant.create".to_owned(),
            kind: ManagementEndpointKind::Write,
            method: ManagementHttpMethod::Post,
            path_pattern: "/api/secret-management/v1/tenant-secrets".to_owned(),
            audience: "praxis-secret".to_owned(),
            exact_permission: ManagementPermission {
                resource: "secret".to_owned(),
                action: "manage_tenant".to_owned(),
            },
            assurance: ManagementAssurancePolicy {
                minimum_acr: "urn:praxis:acr:1".to_owned(),
                required_amr: vec![],
                reauthorization_required: true,
            },
            credential_mode: ManagementCredentialMode::BearerOnly,
            cors: ManagementCorsPolicy {
                mode: ManagementCorsMode::ExactOrigins,
                allow_credentials: false,
                allowed_origins: vec!["https://console.example.com".to_owned()],
                require_origin: true,
            },
            csrf: ManagementCsrfMode::NotApplicableBearerOnly,
            csrf_header_name: None,
            allowed_query_parameters: vec![],
            body: ManagementBodyPolicy {
                maximum_bytes: 96 << 10,
                content_type: Some("application/json".to_owned()),
                strict_json: true,
                dto_policy_id: "secret.tenant.create.v1".to_owned(),
                fields: vec![ManagementFieldPolicy {
                    json_pointer: "/name".to_owned(),
                    kind: ManagementContentKind::PlainText,
                    required: true,
                    minimum_bytes: 1,
                    maximum_bytes: 160,
                    allowed_values: vec![],
                    allowed_schemes: vec![],
                    allowed_origins: vec![],
                }],
            },
            idempotency: ManagementIdempotencyMode::Required,
            expected_version_required: false,
            rate_limit: ManagementRateLimitPolicy {
                maximum_requests: 30,
                window_seconds: 60,
            },
            audit: ManagementAuditPolicy {
                success_event: "secret.tenant.created".to_owned(),
                rejection_event: "secret.management.rejected".to_owned(),
            },
        }
    }

    #[test]
    fn complete_policy_is_valid() {
        assert_eq!(policy().validate(), Ok(()));
    }

    #[test]
    fn mutation_cannot_omit_idempotency() {
        let mut value = policy();
        value.idempotency = ManagementIdempotencyMode::NotApplicable;
        assert_eq!(
            value.validate(),
            Err("management mutation idempotency is required")
        );
    }

    #[test]
    fn code_fields_are_not_treated_as_plain_text_or_urls() {
        let mut value = policy();
        value.body.fields[0].kind = ManagementContentKind::Code;
        assert_eq!(value.validate(), Ok(()));
        value.body.fields[0].allowed_schemes = vec!["https".to_owned()];
        assert_eq!(
            value.validate(),
            Err("management DTO field policy is invalid")
        );
    }

    #[test]
    fn array_wildcard_field_pointer_is_valid() {
        let mut value = policy();
        value.body.fields[0].json_pointer = "/rules/*/name".to_owned();
        assert_eq!(value.validate(), Ok(()));
        value.body.fields[0].json_pointer = "/rules/*/condition/**".to_owned();
        assert_eq!(value.validate(), Ok(()));
        value.body.fields[0].json_pointer = "/rules/**/condition".to_owned();
        assert!(value.validate().is_err());
    }

    #[test]
    fn registry_rejects_duplicate_route_ownership() {
        let first = policy();
        let mut second = policy();
        second.id = "secret.tenant.create.other".to_owned();
        assert_eq!(
            ManagementSecurityApiSchema {
                policies: vec![first, second],
            }
            .validate(),
            Err("management endpoint route policy is duplicated")
        );
    }

    #[test]
    fn shared_policy_fixtures_have_identical_validity() {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Fixtures {
            contract_version: String,
            cases: Vec<Fixture>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fixture {
            name: String,
            valid: bool,
            policy: ManagementEndpointSecurityPolicy,
        }
        let fixtures: Fixtures = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/management-security-policy-v1.json"
        )))
        .unwrap();
        assert_eq!(
            fixtures.contract_version,
            "praxis-management-security-policy-fixtures-v1"
        );
        for fixture in fixtures.cases {
            assert_eq!(
                fixture.policy.validate().is_ok(),
                fixture.valid,
                "{}",
                fixture.name
            );
        }
    }
}
