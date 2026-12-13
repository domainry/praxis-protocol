use super::{
    CODE_AUTHORIZATION_INVALID, CODE_CSRF_INVALID, CODE_ORIGIN_FORBIDDEN, CODE_ORIGIN_REQUIRED,
    CODE_REQUEST_SHAPE_INVALID, CODE_REQUEST_TARGET_INVALID, MAXIMUM_BEARER_BYTES,
    ManagementHttpHooks, ManagementRejection, bearer_token, decode::validate_and_restore_body,
    method_name,
};
use crate::{
    ManagementCredentialMode, ManagementCsrfMode, ManagementEndpointSecurityPolicy,
    ManagementHttpMethod, ManagementIdempotencyMode,
};
use axum::{
    body::Body,
    http::{
        HeaderMap, HeaderValue, Request, StatusCode,
        header::{
            ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_ORIGIN,
            ACCESS_CONTROL_REQUEST_HEADERS, AUTHORIZATION, CONTENT_LENGTH, CONTENT_TYPE, COOKIE,
            ORIGIN, VARY,
        },
    },
    response::Response,
};
use std::collections::BTreeSet;

pub(super) async fn validate_request(
    request: Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
    hooks: &ManagementHttpHooks,
) -> Result<Request<Body>, ManagementRejection> {
    if request.method().as_str() != method_name(policy.method)
        || request.headers().contains_key("transfer-encoding")
        || request.headers().contains_key("content-encoding")
        || invalid_content_length(request.headers())
        || forbidden_request_headers(request.headers())
    {
        return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
    }
    if !valid_query(
        request.uri().query().unwrap_or_default(),
        &policy.allowed_query_parameters,
    ) {
        return Err(bad_request(CODE_REQUEST_TARGET_INVALID));
    }
    if policy.method == ManagementHttpMethod::Get {
        if request.headers().contains_key(CONTENT_TYPE)
            || request.headers().contains_key("idempotency-key")
            || request.headers().contains_key("if-match")
            || content_length(request.headers()).is_some_and(|length| length != 0)
        {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
    } else {
        validate_mutation_headers(&request, policy)?;
    }
    validate_credentials(&request, policy, hooks)?;
    validate_and_restore_body(request, policy).await
}

fn validate_mutation_headers(
    request: &Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
) -> Result<(), ManagementRejection> {
    if policy.body.maximum_bytes == 0 {
        if request.headers().contains_key(CONTENT_TYPE)
            || content_length(request.headers()).is_some_and(|length| length != 0)
        {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
    } else {
        let content_types = header_values(request.headers(), CONTENT_TYPE.as_str());
        let length = content_length(request.headers());
        if content_types.len() != 1
            || content_types[0].trim().to_ascii_lowercase()
                != policy.body.content_type.as_deref().unwrap_or_default()
            || length.is_none_or(|length| length == 0 || length > policy.body.maximum_bytes)
        {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
    }
    if policy.idempotency == ManagementIdempotencyMode::Required {
        let values = header_values(request.headers(), "idempotency-key");
        if values.len() != 1 || !valid_identifier(values[0], 191) {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
    }
    let versions = header_values(request.headers(), "if-match");
    if policy.expected_version_required {
        if versions.len() != 1 || !valid_opaque_header(versions[0]) {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
    } else if !versions.is_empty() {
        return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
    }
    Ok(())
}

fn validate_credentials(
    request: &Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
    hooks: &ManagementHttpHooks,
) -> Result<(), ManagementRejection> {
    match policy.credential_mode {
        ManagementCredentialMode::BearerOnly => {
            if bearer_token(request.headers()).is_none() || request.headers().contains_key(COOKIE) {
                return Err(ManagementRejection {
                    status: StatusCode::UNAUTHORIZED,
                    code: CODE_AUTHORIZATION_INVALID,
                });
            }
        }
        ManagementCredentialMode::CookieSession => {
            let cookies = header_values(request.headers(), COOKIE.as_str());
            if request.headers().contains_key(AUTHORIZATION)
                || cookies.len() != 1
                || cookies[0].trim().is_empty()
            {
                return Err(ManagementRejection {
                    status: StatusCode::UNAUTHORIZED,
                    code: CODE_AUTHORIZATION_INVALID,
                });
            }
            let header_name = policy.csrf_header_name.as_deref().unwrap_or_default();
            let values = header_values(request.headers(), header_name);
            if policy.csrf != ManagementCsrfMode::SessionBoundToken
                || values.len() != 1
                || !valid_opaque_header(values[0])
                || hooks
                    .csrf_verifier
                    .as_ref()
                    .is_none_or(|verifier| !verifier.verify(request, policy, values[0]))
            {
                return Err(ManagementRejection {
                    status: StatusCode::FORBIDDEN,
                    code: CODE_CSRF_INVALID,
                });
            }
        }
    }
    Ok(())
}

pub(super) fn validate_origin(
    request: &Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
) -> Result<Option<String>, ManagementRejection> {
    let values = header_values(request.headers(), ORIGIN.as_str());
    if values.is_empty() {
        return if policy.cors.require_origin {
            Err(ManagementRejection {
                status: StatusCode::FORBIDDEN,
                code: CODE_ORIGIN_REQUIRED,
            })
        } else {
            Ok(None)
        };
    }
    if values.len() != 1
        || values[0] != values[0].trim()
        || values[0] == "null"
        || !policy
            .cors
            .allowed_origins
            .iter()
            .any(|origin| origin == values[0])
    {
        return Err(ManagementRejection {
            status: StatusCode::FORBIDDEN,
            code: CODE_ORIGIN_FORBIDDEN,
        });
    }
    Ok(Some(values[0].to_owned()))
}

pub(super) fn preflight_shape_invalid(request: &Request<Body>) -> bool {
    request.headers().contains_key(AUTHORIZATION)
        || request.headers().contains_key(COOKIE)
        || request.headers().contains_key(CONTENT_TYPE)
        || request.headers().contains_key("content-encoding")
        || request.headers().contains_key("idempotency-key")
        || request
            .headers()
            .contains_key("access-control-request-private-network")
        || invalid_content_length(request.headers())
        || content_length(request.headers()).is_some_and(|length| length != 0)
}

fn forbidden_request_headers(headers: &HeaderMap) -> bool {
    [
        "forwarded",
        "x-forwarded-for",
        "x-forwarded-host",
        "x-forwarded-proto",
        "x-tenant-id",
        "x-domainry-tenant-id",
        "x-praxis-tenant-id",
        "x-user-id",
        "x-domainry-user-id",
        "x-principal-id",
        "x-authorization-revision",
        "dpop",
        "access-control-request-method",
        "access-control-request-headers",
        "access-control-request-private-network",
    ]
    .iter()
    .any(|name| headers.contains_key(*name))
}

fn valid_query(raw: &str, allowed: &[String]) -> bool {
    if raw.is_empty() {
        return true;
    }
    let mut seen = BTreeSet::new();
    raw.split('&').all(|entry| {
        if entry.is_empty() {
            return false;
        }
        let (key, value) = entry.split_once('=').unwrap_or((entry, ""));
        let Some(key) = decode_query_component(key) else {
            return false;
        };
        decode_query_component(value).is_some()
            && allowed.iter().any(|allowed| allowed == &key)
            && seen.insert(key)
    })
}

fn decode_query_component(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                decoded.push(hexadecimal(bytes[index + 1])? << 4 | hexadecimal(bytes[index + 2])?);
                index += 3;
            }
            b'%' => return None,
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).ok()
}

pub(super) fn requested_header_names(headers: &HeaderMap) -> Option<Vec<String>> {
    let mut seen = BTreeSet::new();
    for value in header_values(headers, ACCESS_CONTROL_REQUEST_HEADERS.as_str()) {
        for entry in value.split(',') {
            let entry = entry.trim().to_ascii_lowercase();
            if entry.is_empty() || !seen.insert(entry) {
                return None;
            }
        }
    }
    Some(seen.into_iter().collect())
}

pub(super) fn expected_preflight_headers(policy: &ManagementEndpointSecurityPolicy) -> Vec<String> {
    let mut values = BTreeSet::new();
    if policy.credential_mode == ManagementCredentialMode::BearerOnly {
        values.insert("authorization".to_owned());
    }
    if policy.method != ManagementHttpMethod::Get {
        if policy.body.maximum_bytes > 0 {
            values.insert("content-type".to_owned());
        }
        if policy.idempotency == ManagementIdempotencyMode::Required {
            values.insert("idempotency-key".to_owned());
        }
        if policy.expected_version_required {
            values.insert("if-match".to_owned());
        }
    }
    if let Some(header) = &policy.csrf_header_name {
        values.insert(header.to_ascii_lowercase());
    }
    values.into_iter().collect()
}

pub(super) fn canonical_header_names(values: &[String]) -> Vec<String> {
    values
        .iter()
        .map(|value| {
            value
                .split('-')
                .map(|part| {
                    let mut characters = part.chars();
                    characters.next().map_or_else(String::new, |first| {
                        first.to_ascii_uppercase().to_string() + characters.as_str()
                    })
                })
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect()
}

pub(super) fn valid_identifier(value: &str, maximum: usize) -> bool {
    !value.is_empty()
        && value == value.trim()
        && value.len() <= maximum
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

pub(super) fn valid_opaque_header(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAXIMUM_BEARER_BYTES
        && value == value.trim()
        && !value.contains(['\r', '\n', '\0'])
}

pub(super) fn contains_encoded_control(value: &str) -> bool {
    let bytes = value.as_bytes();
    (0..bytes.len().saturating_sub(2)).any(|index| {
        if bytes[index] != b'%' {
            return false;
        }
        let Some(high) = hexadecimal(bytes[index + 1]) else {
            return false;
        };
        let Some(low) = hexadecimal(bytes[index + 2]) else {
            return false;
        };
        let decoded = high << 4 | low;
        decoded < 0x20 || decoded == 0x7f
    })
}

fn hexadecimal(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

pub(super) fn content_length(headers: &HeaderMap) -> Option<u64> {
    let values = header_values(headers, CONTENT_LENGTH.as_str());
    if values.len() != 1 {
        return None;
    }
    values[0].parse().ok()
}

fn invalid_content_length(headers: &HeaderMap) -> bool {
    let raw = headers.get_all(CONTENT_LENGTH);
    let mut values = raw.iter();
    let Some(value) = values.next() else {
        return false;
    };
    values.next().is_some()
        || value
            .to_str()
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .is_none()
}

pub(super) fn single_header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let values = header_values(headers, name);
    if values.len() == 1 {
        Some(values[0])
    } else {
        None
    }
}

pub(super) fn header_values<'a>(headers: &'a HeaderMap, name: &str) -> Vec<&'a str> {
    let mut values = Vec::new();
    for value in headers.get_all(name) {
        let Ok(value) = value.to_str() else {
            return vec!["\0"];
        };
        values.push(value);
    }
    values
}

pub(super) fn bad_request(code: &'static str) -> ManagementRejection {
    ManagementRejection {
        status: StatusCode::BAD_REQUEST,
        code,
    }
}

pub(super) fn apply_security_headers(response: &mut Response) {
    let headers = response.headers_mut();
    headers.insert("cache-control", HeaderValue::from_static("no-store"));
    headers.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'none'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'",
        ),
    );
    headers.insert(
        "cross-origin-resource-policy",
        HeaderValue::from_static("same-site"),
    );
    headers.insert(
        "permissions-policy",
        HeaderValue::from_static("camera=(), geolocation=(), microphone=()"),
    );
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
}

pub(super) fn apply_origin_headers(
    response: &mut Response,
    policy: &ManagementEndpointSecurityPolicy,
    origin: Option<&str>,
) {
    let Some(origin) = origin else {
        return;
    };
    if let Ok(value) = HeaderValue::from_str(origin) {
        response
            .headers_mut()
            .insert(ACCESS_CONTROL_ALLOW_ORIGIN, value);
    }
    if policy.cors.allow_credentials {
        response.headers_mut().insert(
            ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
    }
    append_vary(response.headers_mut(), "Origin");
}

pub(super) fn append_vary(headers: &mut HeaderMap, value: &'static str) {
    if headers
        .get_all(VARY)
        .iter()
        .filter_map(|entry| entry.to_str().ok())
        .flat_map(|entry| entry.split(','))
        .any(|entry| entry.trim().eq_ignore_ascii_case(value))
    {
        return;
    }
    headers.append(VARY, HeaderValue::from_static(value));
}
