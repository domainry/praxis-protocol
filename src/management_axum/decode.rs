use super::{
    CODE_BODY_FIELD_INVALID, CODE_BODY_FIELD_UNDECLARED, CODE_BODY_INVALID,
    CODE_REQUEST_SHAPE_INVALID, CODE_RICH_TEXT_POLICY_REQUIRED, ManagementRejection,
    validate::{bad_request, contains_encoded_control, content_length, valid_identifier},
};
use crate::{ManagementContentKind, ManagementEndpointSecurityPolicy, ManagementFieldPolicy};
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use serde::{Deserialize, de};
use serde_json::Value;
use std::{collections::BTreeSet, fmt};
use url::Url;

pub(super) async fn validate_and_restore_body(
    request: Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
) -> Result<Request<Body>, ManagementRejection> {
    let (parts, body) = request.into_parts();
    let maximum = if policy.body.maximum_bytes == 0 {
        1
    } else {
        policy.body.maximum_bytes as usize + 1
    };
    let bytes = to_bytes(body, maximum)
        .await
        .map_err(|_| bad_request(CODE_BODY_INVALID))?;
    if policy.body.maximum_bytes == 0 {
        if !bytes.is_empty() {
            return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
        }
        return Ok(Request::from_parts(parts, Body::empty()));
    }
    if bytes.is_empty() || bytes.len() as u64 > policy.body.maximum_bytes {
        return Err(bad_request(CODE_BODY_INVALID));
    }
    if content_length(&parts.headers) != Some(bytes.len() as u64) {
        return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
    }
    validate_json_body(&bytes, &policy.body.fields)?;
    Ok(Request::from_parts(parts, Body::from(bytes)))
}

pub(super) fn validate_json_body(
    bytes: &[u8],
    fields: &[ManagementFieldPolicy],
) -> Result<(), ManagementRejection> {
    serde_json::from_slice::<NoDuplicateJson>(bytes).map_err(|_| bad_request(CODE_BODY_INVALID))?;
    let value: Value = serde_json::from_slice(bytes).map_err(|_| bad_request(CODE_BODY_INVALID))?;
    let mut strings = Vec::new();
    collect_strings(&value, String::new(), &mut strings);
    for (pointer, _) in &strings {
        if fields
            .iter()
            .filter(|field| pointer_matches(&field.json_pointer, pointer))
            .count()
            != 1
        {
            return Err(bad_request(CODE_BODY_FIELD_UNDECLARED));
        }
    }
    for field in fields {
        let values = values_at_pointer_pattern(&value, &field.json_pointer);
        if values.is_empty() {
            if field.required {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            }
            continue;
        }
        for value in values {
            let Some(value) = value.as_str() else {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            };
            validate_string_field(value, field)?;
        }
    }
    Ok(())
}

fn validate_string_field(
    value: &str,
    field: &ManagementFieldPolicy,
) -> Result<(), ManagementRejection> {
    if value.len() < field.minimum_bytes as usize || value.len() > field.maximum_bytes as usize {
        return Err(bad_request(CODE_BODY_FIELD_INVALID));
    }
    match field.kind {
        ManagementContentKind::OpaqueId => {
            if !valid_identifier(value, field.maximum_bytes as usize) {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            }
        }
        ManagementContentKind::Enum => {
            if !field.allowed_values.iter().any(|allowed| allowed == value) {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            }
        }
        ManagementContentKind::PlainText => {
            if value.contains(['<', '>']) || value.chars().any(char::is_control) {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            }
        }
        ManagementContentKind::Url => {
            if !valid_managed_url(value, field) {
                return Err(bad_request(CODE_BODY_FIELD_INVALID));
            }
        }
        ManagementContentKind::Markdown | ManagementContentKind::RichText => {
            return Err(bad_request(CODE_RICH_TEXT_POLICY_REQUIRED));
        }
        ManagementContentKind::Code
        | ManagementContentKind::Template
        | ManagementContentKind::Query
        | ManagementContentKind::Secret => {}
    }
    Ok(())
}

fn valid_managed_url(value: &str, field: &ManagementFieldPolicy) -> bool {
    if value != value.trim()
        || value.chars().any(char::is_control)
        || contains_encoded_control(value)
    {
        return false;
    }
    let Ok(parsed) = Url::parse(value) else {
        return false;
    };
    if parsed.host_str().is_none()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.scheme() != parsed.scheme().to_ascii_lowercase()
        || !field
            .allowed_schemes
            .iter()
            .any(|scheme| scheme == parsed.scheme())
    {
        return false;
    }
    field.allowed_origins.is_empty()
        || field
            .allowed_origins
            .iter()
            .any(|origin| origin == &parsed.origin().ascii_serialization())
}

fn collect_strings<'a>(value: &'a Value, pointer: String, result: &mut Vec<(String, &'a str)>) {
    match value {
        Value::String(value) => result.push((pointer, value)),
        Value::Array(values) => {
            for (index, value) in values.iter().enumerate() {
                collect_strings(value, format!("{pointer}/{index}"), result);
            }
        }
        Value::Object(values) => {
            for (key, value) in values {
                collect_strings(value, format!("{pointer}/{}", escape_pointer(key)), result);
            }
        }
        _ => {}
    }
}

fn pointer_matches(pattern: &str, pointer: &str) -> bool {
    let patterns = pattern
        .trim_start_matches('/')
        .split('/')
        .collect::<Vec<_>>();
    let pointers = pointer
        .trim_start_matches('/')
        .split('/')
        .collect::<Vec<_>>();
    if patterns.last() == Some(&"**") {
        let prefix = &patterns[..patterns.len() - 1];
        return pointers.len() > prefix.len()
            && prefix.iter().zip(&pointers).all(|(pattern, value)| {
                *pattern == *value || *pattern == "*" && valid_decimal_index(value)
            });
    }
    patterns.len() == pointers.len()
        && patterns.iter().zip(pointers).all(|(pattern, value)| {
            *pattern == value || *pattern == "*" && valid_decimal_index(value)
        })
}

fn values_at_pointer_pattern<'a>(value: &'a Value, pointer: &str) -> Vec<&'a Value> {
    let mut current = vec![value];
    for token in pointer.trim_start_matches('/').split('/') {
        let mut next = Vec::new();
        if token == "**" {
            for value in current {
                collect_string_values(value, &mut next);
            }
            return next;
        }
        for value in current {
            if token == "*" {
                if let Value::Array(values) = value {
                    next.extend(values);
                }
                continue;
            }
            let token = unescape_pointer(token);
            match value {
                Value::Object(values) => {
                    if let Some(value) = values.get(&token) {
                        next.push(value);
                    }
                }
                Value::Array(values) => {
                    if let Ok(index) = token.parse::<usize>()
                        && valid_decimal_index(&token)
                        && let Some(value) = values.get(index)
                    {
                        next.push(value);
                    }
                }
                _ => {}
            }
        }
        current = next;
    }
    current
}

fn collect_string_values<'a>(value: &'a Value, result: &mut Vec<&'a Value>) {
    match value {
        Value::String(_) => result.push(value),
        Value::Array(values) => {
            for value in values {
                collect_string_values(value, result);
            }
        }
        Value::Object(values) => {
            for value in values.values() {
                collect_string_values(value, result);
            }
        }
        _ => {}
    }
}

fn escape_pointer(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}

fn unescape_pointer(value: &str) -> String {
    value.replace("~1", "/").replace("~0", "~")
}

fn valid_decimal_index(value: &str) -> bool {
    !value.is_empty()
        && (value == "0" || !value.starts_with('0'))
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<usize>().is_ok_and(|value| value <= 1_000_000)
}

struct NoDuplicateJson;

impl<'de> Deserialize<'de> for NoDuplicateJson {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(NoDuplicateJsonVisitor)
    }
}

struct NoDuplicateJsonVisitor;

impl<'de> de::Visitor<'de> for NoDuplicateJsonVisitor {
    type Value = NoDuplicateJson;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value without duplicate object fields")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut names = BTreeSet::new();
        while let Some(name) = map.next_key::<String>()? {
            if !names.insert(name) {
                return Err(de::Error::custom("duplicate JSON object field"));
            }
            map.next_value::<NoDuplicateJson>()?;
        }
        Ok(NoDuplicateJson)
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: de::SeqAccess<'de>,
    {
        while sequence.next_element::<NoDuplicateJson>()?.is_some() {}
        Ok(NoDuplicateJson)
    }

    fn visit_bool<E>(self, _value: bool) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_i64<E>(self, _value: i64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_u64<E>(self, _value: u64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_f64<E>(self, _value: f64) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_str<E>(self, _value: &str) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_string<E>(self, _value: String) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(NoDuplicateJson)
    }
}
