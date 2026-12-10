use crate::{
    ManagementContentKind, ManagementCredentialMode, ManagementCsrfMode,
    ManagementEndpointSecurityPolicy, ManagementFieldPolicy, ManagementHttpMethod,
    ManagementIdempotencyMode, ManagementSecurityApiSchema,
};
use axum::{
    Router,
    body::{Body, to_bytes},
    handler::Handler,
    http::{
        HeaderMap, HeaderValue, Request, StatusCode,
        header::{
            ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS,
            ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_MAX_AGE,
            ACCESS_CONTROL_REQUEST_HEADERS, ACCESS_CONTROL_REQUEST_METHOD, AUTHORIZATION,
            CONTENT_LENGTH, CONTENT_TYPE, COOKIE, ORIGIN, VARY,
        },
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{MethodFilter, MethodRouter},
};
use serde::{Deserialize, de};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    sync::Arc,
};
use url::Url;

pub const CODE_ROUTE_NOT_FOUND: &str = "management.route_not_found";
pub const CODE_ORIGIN_REQUIRED: &str = "management.origin_required";
pub const CODE_ORIGIN_FORBIDDEN: &str = "management.origin_forbidden";
pub const CODE_PREFLIGHT_INVALID: &str = "management.preflight_invalid";
pub const CODE_REQUEST_TARGET_INVALID: &str = "management.request_target_invalid";
pub const CODE_REQUEST_SHAPE_INVALID: &str = "management.request_shape_invalid";
pub const CODE_AUTHORIZATION_INVALID: &str = "management.authorization_invalid";
pub const CODE_CSRF_INVALID: &str = "management.csrf_invalid";
pub const CODE_BODY_INVALID: &str = "management.body_invalid";
pub const CODE_BODY_FIELD_INVALID: &str = "management.body_field_invalid";
pub const CODE_BODY_FIELD_UNDECLARED: &str = "management.body_field_undeclared";
pub const CODE_RICH_TEXT_POLICY_REQUIRED: &str = "management.rich_text_policy_required";

const MAXIMUM_BEARER_BYTES: usize = 16 << 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManagementRejection {
    pub status: StatusCode,
    pub code: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManagementPrincipalFacts {
    pub tenant_id: String,
    pub user_id: String,
    pub authorization_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagementRejectionEvent {
    pub policy_id: String,
    pub audit_event: String,
    pub method: String,
    pub reason: String,
    pub origin_digest: String,
    pub principal: ManagementPrincipalFacts,
}

pub trait ManagementRejectionResponder: Send + Sync {
    fn respond(&self, rejection: ManagementRejection) -> Response;
}

pub trait ManagementRejectionObserver: Send + Sync {
    fn observe(&self, event: ManagementRejectionEvent);
}

pub trait ManagementCsrfVerifier: Send + Sync {
    fn verify(
        &self,
        request: &Request<Body>,
        policy: &ManagementEndpointSecurityPolicy,
        header_value: &str,
    ) -> bool;
}

#[derive(Clone)]
pub struct ManagementHttpHooks {
    responder: Arc<dyn ManagementRejectionResponder>,
    observer: Option<Arc<dyn ManagementRejectionObserver>>,
    csrf_verifier: Option<Arc<dyn ManagementCsrfVerifier>>,
}

impl Default for ManagementHttpHooks {
    fn default() -> Self {
        Self {
            responder: Arc::new(DefaultRejectionResponder),
            observer: None,
            csrf_verifier: None,
        }
    }
}

impl ManagementHttpHooks {
    pub fn with_responder(mut self, responder: Arc<dyn ManagementRejectionResponder>) -> Self {
        self.responder = responder;
        self
    }

    pub fn with_observer(mut self, observer: Arc<dyn ManagementRejectionObserver>) -> Self {
        self.observer = Some(observer);
        self
    }

    pub fn with_csrf_verifier(mut self, verifier: Arc<dyn ManagementCsrfVerifier>) -> Self {
        self.csrf_verifier = Some(verifier);
        self
    }
}

struct DefaultRejectionResponder;

impl ManagementRejectionResponder for DefaultRejectionResponder {
    fn respond(&self, rejection: ManagementRejection) -> Response {
        let mut response = (
            rejection.status,
            axum::Json(serde_json::json!({"error": rejection.code})),
        )
            .into_response();
        if rejection.status == StatusCode::UNAUTHORIZED {
            response
                .headers_mut()
                .insert("www-authenticate", HeaderValue::from_static("Bearer"));
        }
        response
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ManagementHttpError {
    #[error("management HTTP policy registry is invalid")]
    InvalidPolicyRegistry,
    #[error("management HTTP cookie policy requires a CSRF verifier")]
    MissingCsrfVerifier,
    #[error("management HTTP endpoint policy is unknown")]
    UnknownPolicy,
    #[error("management HTTP endpoint policy is already bound")]
    DuplicateBinding,
    #[error("management HTTP policy registry has unbound endpoints")]
    UnboundPolicy,
}

#[derive(Clone)]
pub struct ManagementPolicy(Arc<ManagementEndpointSecurityPolicy>);

impl ManagementPolicy {
    pub fn get(&self) -> &ManagementEndpointSecurityPolicy {
        &self.0
    }
}

#[derive(Clone)]
struct EndpointState {
    policy: Arc<ManagementEndpointSecurityPolicy>,
    hooks: ManagementHttpHooks,
}

#[derive(Clone)]
struct PreflightState {
    policies: Arc<Vec<Arc<ManagementEndpointSecurityPolicy>>>,
    hooks: ManagementHttpHooks,
}

pub struct ManagementRouter<S = ()> {
    policies: BTreeMap<String, Arc<ManagementEndpointSecurityPolicy>>,
    policies_by_path: BTreeMap<String, Vec<Arc<ManagementEndpointSecurityPolicy>>>,
    routes: BTreeMap<String, MethodRouter<S>>,
    bound: BTreeSet<String>,
    hooks: ManagementHttpHooks,
}

impl<S> ManagementRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    pub fn new(
        policies: Vec<ManagementEndpointSecurityPolicy>,
        hooks: ManagementHttpHooks,
    ) -> Result<Self, ManagementHttpError> {
        if (ManagementSecurityApiSchema {
            policies: policies.clone(),
        })
        .validate()
        .is_err()
        {
            return Err(ManagementHttpError::InvalidPolicyRegistry);
        }
        if policies.iter().any(|policy| {
            policy.credential_mode == ManagementCredentialMode::CookieSession
                && hooks.csrf_verifier.is_none()
        }) {
            return Err(ManagementHttpError::MissingCsrfVerifier);
        }
        let mut indexed = BTreeMap::new();
        let mut by_path: BTreeMap<String, Vec<Arc<ManagementEndpointSecurityPolicy>>> =
            BTreeMap::new();
        for policy in policies {
            let policy = Arc::new(policy);
            indexed.insert(policy.id.clone(), Arc::clone(&policy));
            by_path
                .entry(policy.path_pattern.clone())
                .or_default()
                .push(policy);
        }
        Ok(Self {
            policies: indexed,
            policies_by_path: by_path,
            routes: BTreeMap::new(),
            bound: BTreeSet::new(),
            hooks,
        })
    }

    pub fn bind<H, T>(mut self, policy_id: &str, handler: H) -> Result<Self, ManagementHttpError>
    where
        H: Handler<T, S>,
        T: 'static,
    {
        let policy = self
            .policies
            .get(policy_id)
            .cloned()
            .ok_or(ManagementHttpError::UnknownPolicy)?;
        if !self.bound.insert(policy_id.to_owned()) {
            return Err(ManagementHttpError::DuplicateBinding);
        }
        let endpoint = EndpointState {
            policy: Arc::clone(&policy),
            hooks: self.hooks.clone(),
        };
        let method_router = MethodRouter::new()
            .on(method_filter(policy.method), handler)
            .route_layer(middleware::from_fn_with_state(endpoint, enforce_endpoint));
        let path = policy.path_pattern.clone();
        let merged = self
            .routes
            .remove(&path)
            .map_or(method_router.clone(), |existing| {
                existing.merge(method_router)
            });
        self.routes.insert(path, merged);
        Ok(self)
    }

    pub fn finish(mut self) -> Result<Router<S>, ManagementHttpError> {
        if self.bound.len() != self.policies.len() {
            return Err(ManagementHttpError::UnboundPolicy);
        }
        let mut router = Router::new();
        for (path, policies) in self.policies_by_path {
            let routes = self
                .routes
                .remove(&path)
                .ok_or(ManagementHttpError::UnboundPolicy)?;
            let state = PreflightState {
                policies: Arc::new(policies),
                hooks: self.hooks.clone(),
            };
            let preflight =
                MethodRouter::new().on(MethodFilter::OPTIONS, move |request: Request<Body>| {
                    let state = state.clone();
                    async move { handle_preflight(state, request).await }
                });
            let hooks = self.hooks.clone();
            let methods = routes
                .merge(preflight)
                .fallback(move |request: Request<Body>| {
                    let hooks = hooks.clone();
                    async move {
                        let metadata = RequestMetadata::from_request(&request);
                        reject(
                            &hooks,
                            &metadata,
                            None,
                            ManagementRejection {
                                status: StatusCode::NOT_FOUND,
                                code: CODE_ROUTE_NOT_FOUND,
                            },
                        )
                    }
                });
            router = router.route(&path, methods);
        }
        Ok(router)
    }
}

pub fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let values = header_values(headers, AUTHORIZATION.as_str());
    if values.len() != 1 {
        return None;
    }
    let value = values[0];
    if value.len() > MAXIMUM_BEARER_BYTES || value.contains(',') {
        return None;
    }
    let mut parts = value.split(' ');
    let scheme = parts.next()?;
    let token = parts.next()?;
    if parts.next().is_some()
        || !scheme.eq_ignore_ascii_case("Bearer")
        || !valid_opaque_header(token)
        || value != format!("{scheme} {token}")
    {
        return None;
    }
    Some(token)
}

async fn enforce_endpoint(
    axum::extract::State(state): axum::extract::State<EndpointState>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    request
        .extensions_mut()
        .insert(ManagementPolicy(Arc::clone(&state.policy)));
    let metadata = RequestMetadata::from_request(&request);
    let allowed_origin = match validate_origin(&request, &state.policy) {
        Ok(origin) => origin,
        Err(rejection) => return reject(&state.hooks, &metadata, Some(&state.policy), rejection),
    };
    let request = match validate_request(request, &state.policy, &state.hooks).await {
        Ok(request) => request,
        Err(rejection) => {
            let mut response = reject(&state.hooks, &metadata, Some(&state.policy), rejection);
            apply_origin_headers(&mut response, &state.policy, allowed_origin.as_deref());
            return response;
        }
    };
    let mut response = next.run(request).await;
    apply_security_headers(&mut response);
    apply_origin_headers(&mut response, &state.policy, allowed_origin.as_deref());
    response
}

async fn handle_preflight(state: PreflightState, request: Request<Body>) -> Response {
    let metadata = RequestMetadata::from_request(&request);
    if preflight_shape_invalid(&request) {
        return reject(
            &state.hooks,
            &metadata,
            None,
            ManagementRejection {
                status: StatusCode::FORBIDDEN,
                code: CODE_PREFLIGHT_INVALID,
            },
        );
    }
    let requested_methods =
        header_values(request.headers(), ACCESS_CONTROL_REQUEST_METHOD.as_str());
    if requested_methods.len() != 1 {
        return reject_preflight(&state.hooks, &metadata, None);
    }
    let Some(policy) = state
        .policies
        .iter()
        .find(|policy| method_name(policy.method) == requested_methods[0].trim())
    else {
        return reject_preflight(&state.hooks, &metadata, None);
    };
    let allowed_origin = match validate_origin(&request, policy) {
        Ok(origin) => origin,
        Err(rejection) => return reject(&state.hooks, &metadata, Some(policy), rejection),
    };
    let expected = expected_preflight_headers(policy);
    let requested = requested_header_names(request.headers());
    if requested.as_ref() != Some(&expected) {
        return reject_preflight(&state.hooks, &metadata, Some(policy));
    }
    if !matches!(to_bytes(request.into_body(), 1).await, Ok(body) if body.is_empty()) {
        return reject_preflight(&state.hooks, &metadata, Some(policy));
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    apply_security_headers(&mut response);
    apply_origin_headers(&mut response, policy, allowed_origin.as_deref());
    response.headers_mut().insert(
        ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(method_name(policy.method)),
    );
    if !expected.is_empty()
        && let Ok(value) = HeaderValue::from_str(&canonical_header_names(&expected).join(", "))
    {
        response
            .headers_mut()
            .insert(ACCESS_CONTROL_ALLOW_HEADERS, value);
    }
    response
        .headers_mut()
        .insert(ACCESS_CONTROL_MAX_AGE, HeaderValue::from_static("600"));
    append_vary(response.headers_mut(), "Access-Control-Request-Method");
    append_vary(response.headers_mut(), "Access-Control-Request-Headers");
    response
}

fn reject_preflight(
    hooks: &ManagementHttpHooks,
    metadata: &RequestMetadata,
    policy: Option<&ManagementEndpointSecurityPolicy>,
) -> Response {
    reject(
        hooks,
        metadata,
        policy,
        ManagementRejection {
            status: StatusCode::FORBIDDEN,
            code: CODE_PREFLIGHT_INVALID,
        },
    )
}

async fn validate_request(
    request: Request<Body>,
    policy: &ManagementEndpointSecurityPolicy,
    hooks: &ManagementHttpHooks,
) -> Result<Request<Body>, ManagementRejection> {
    if request.method().as_str() != method_name(policy.method)
        || request.headers().contains_key("transfer-encoding")
        || request.headers().contains_key("content-encoding")
        || invalid_content_length(request.headers())
        || forbidden_request_headers(request.headers())
        || !valid_query(
            request.uri().query().unwrap_or_default(),
            &policy.allowed_query_parameters,
        )
    {
        return Err(bad_request(CODE_REQUEST_SHAPE_INVALID));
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

async fn validate_and_restore_body(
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

fn validate_json_body(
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

fn validate_origin(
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

fn reject(
    hooks: &ManagementHttpHooks,
    metadata: &RequestMetadata,
    policy: Option<&ManagementEndpointSecurityPolicy>,
    rejection: ManagementRejection,
) -> Response {
    if let Some(observer) = &hooks.observer {
        let origin_digest = metadata
            .origin
            .as_deref()
            .map_or_else(String::new, |origin| {
                let digest = Sha256::digest(origin.as_bytes());
                digest.iter().map(|byte| format!("{byte:02x}")).collect()
            });
        observer.observe(ManagementRejectionEvent {
            policy_id: policy
                .map_or("management.unknown", |value| value.id.as_str())
                .to_owned(),
            audit_event: policy
                .map_or("", |value| value.audit.rejection_event.as_str())
                .to_owned(),
            method: metadata.method.clone(),
            reason: rejection.code.to_owned(),
            origin_digest,
            principal: metadata.principal.clone(),
        });
    }
    let mut response = hooks.responder.respond(rejection);
    apply_security_headers(&mut response);
    response
}

#[derive(Clone)]
struct RequestMetadata {
    method: String,
    origin: Option<String>,
    principal: ManagementPrincipalFacts,
}

impl RequestMetadata {
    fn from_request(request: &Request<Body>) -> Self {
        Self {
            method: request.method().as_str().to_owned(),
            origin: single_header(request.headers(), ORIGIN.as_str()).map(str::to_owned),
            principal: request
                .extensions()
                .get::<ManagementPrincipalFacts>()
                .cloned()
                .unwrap_or_default(),
        }
    }
}

fn preflight_shape_invalid(request: &Request<Body>) -> bool {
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

fn requested_header_names(headers: &HeaderMap) -> Option<Vec<String>> {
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

fn expected_preflight_headers(policy: &ManagementEndpointSecurityPolicy) -> Vec<String> {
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

fn canonical_header_names(values: &[String]) -> Vec<String> {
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

fn valid_identifier(value: &str, maximum: usize) -> bool {
    !value.is_empty()
        && value == value.trim()
        && value.len() <= maximum
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-'))
}

fn valid_opaque_header(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAXIMUM_BEARER_BYTES
        && value == value.trim()
        && !value.contains(['\r', '\n', '\0'])
}

fn contains_encoded_control(value: &str) -> bool {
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

fn content_length(headers: &HeaderMap) -> Option<u64> {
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

fn single_header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let values = header_values(headers, name);
    (values.len() == 1).then_some(values[0])
}

fn header_values<'a>(headers: &'a HeaderMap, name: &str) -> Vec<&'a str> {
    let mut values = Vec::new();
    for value in headers.get_all(name) {
        let Ok(value) = value.to_str() else {
            return vec!["\0"];
        };
        values.push(value);
    }
    values
}

fn method_filter(method: ManagementHttpMethod) -> MethodFilter {
    match method {
        ManagementHttpMethod::Get => MethodFilter::GET,
        ManagementHttpMethod::Post => MethodFilter::POST,
        ManagementHttpMethod::Put => MethodFilter::PUT,
        ManagementHttpMethod::Patch => MethodFilter::PATCH,
        ManagementHttpMethod::Delete => MethodFilter::DELETE,
    }
}

const fn method_name(method: ManagementHttpMethod) -> &'static str {
    match method {
        ManagementHttpMethod::Get => "GET",
        ManagementHttpMethod::Post => "POST",
        ManagementHttpMethod::Put => "PUT",
        ManagementHttpMethod::Patch => "PATCH",
        ManagementHttpMethod::Delete => "DELETE",
    }
}

fn bad_request(code: &'static str) -> ManagementRejection {
    ManagementRejection {
        status: StatusCode::BAD_REQUEST,
        code,
    }
}

fn apply_security_headers(response: &mut Response) {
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

fn apply_origin_headers(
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

fn append_vary(headers: &mut HeaderMap, value: &'static str) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MANAGEMENT_ENDPOINT_SECURITY_CONTRACT_VERSION, ManagementAssurancePolicy,
        ManagementAuditPolicy, ManagementBodyPolicy, ManagementCorsMode, ManagementCorsPolicy,
        ManagementEndpointKind, ManagementPermission, ManagementRateLimitPolicy,
    };
    use axum::body::to_bytes;
    use axum::http::Method;
    use serde::Deserialize;
    use tower::ServiceExt;

    fn mutation_policy() -> ManagementEndpointSecurityPolicy {
        ManagementEndpointSecurityPolicy {
            contract_version: MANAGEMENT_ENDPOINT_SECURITY_CONTRACT_VERSION.to_owned(),
            id: "test.item.create".to_owned(),
            kind: ManagementEndpointKind::Write,
            method: ManagementHttpMethod::Post,
            path_pattern: "/api/test-management/v1/items".to_owned(),
            audience: "praxis-test".to_owned(),
            exact_permission: ManagementPermission {
                resource: "test.item".to_owned(),
                action: "create".to_owned(),
            },
            assurance: ManagementAssurancePolicy {
                minimum_acr: "identity.authenticated".to_owned(),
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
                maximum_bytes: 4096,
                content_type: Some("application/json".to_owned()),
                strict_json: true,
                dto_policy_id: "test.item.create.v1".to_owned(),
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
                success_event: "test.item.created".to_owned(),
                rejection_event: "test.management.rejected".to_owned(),
            },
        }
    }

    async fn accepted() -> StatusCode {
        StatusCode::NO_CONTENT
    }

    #[tokio::test]
    async fn shared_request_fixtures_match_axum_execution() {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Fixtures {
            contract_version: String,
            cases: Vec<Fixture>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Fixture {
            name: String,
            method: String,
            path: String,
            headers: Vec<[String; 2]>,
            body: String,
            expected_status: u16,
            expected_code: String,
        }
        let fixtures: Fixtures = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/fixtures/management-http-request-v1.json"
        )))
        .unwrap();
        assert_eq!(
            fixtures.contract_version,
            "praxis-management-http-request-fixtures-v1"
        );
        let app: Router =
            ManagementRouter::<()>::new(vec![mutation_policy()], ManagementHttpHooks::default())
                .unwrap()
                .bind("test.item.create", accepted)
                .unwrap()
                .finish()
                .unwrap();
        for fixture in fixtures.cases {
            let mut builder = Request::builder()
                .method(fixture.method.parse::<Method>().unwrap())
                .uri(fixture.path)
                .header(CONTENT_LENGTH, fixture.body.len().to_string());
            for [name, value] in fixture.headers {
                builder = builder.header(name, value);
            }
            let response = app
                .clone()
                .oneshot(builder.body(Body::from(fixture.body)).unwrap())
                .await
                .unwrap();
            let status = response.status();
            let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
            assert_eq!(status.as_u16(), fixture.expected_status, "{}", fixture.name);
            if !fixture.expected_code.is_empty() {
                assert!(
                    String::from_utf8_lossy(&body).contains(&fixture.expected_code),
                    "{}",
                    fixture.name
                );
            }
        }
    }

    #[test]
    fn wildcard_array_fields_preserve_code_and_reject_plain_text_markup() {
        let value = serde_json::json!({"rules": [{"name": "safe", "expression": "<tag>"}]});
        let fields = vec![
            ManagementFieldPolicy {
                json_pointer: "/rules/*/name".to_owned(),
                kind: ManagementContentKind::PlainText,
                required: true,
                minimum_bytes: 1,
                maximum_bytes: 160,
                allowed_values: vec![],
                allowed_schemes: vec![],
                allowed_origins: vec![],
            },
            ManagementFieldPolicy {
                json_pointer: "/rules/*/expression".to_owned(),
                kind: ManagementContentKind::Code,
                required: true,
                minimum_bytes: 1,
                maximum_bytes: 4096,
                allowed_values: vec![],
                allowed_schemes: vec![],
                allowed_origins: vec![],
            },
        ];
        validate_json_body(serde_json::to_vec(&value).unwrap().as_slice(), &fields).unwrap();
    }

    #[test]
    fn recursive_tail_matches_only_string_leaves_in_declared_subtree() {
        let value = serde_json::json!({
            "rules": [{"condition": {"logic": "and", "conditions": [{"operator": "regex", "value": "<script>"}]}}]
        });
        let fields = vec![ManagementFieldPolicy {
            json_pointer: "/rules/*/condition/**".to_owned(),
            kind: ManagementContentKind::Query,
            required: true,
            minimum_bytes: 1,
            maximum_bytes: 4096,
            allowed_values: vec![],
            allowed_schemes: vec![],
            allowed_origins: vec![],
        }];
        validate_json_body(serde_json::to_vec(&value).unwrap().as_slice(), &fields).unwrap();
    }
}
