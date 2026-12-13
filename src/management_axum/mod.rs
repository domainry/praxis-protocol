use crate::{
    ManagementCredentialMode, ManagementEndpointSecurityPolicy, ManagementHttpMethod,
    ManagementSecurityApiSchema,
};
use axum::{
    Router,
    body::{Body, to_bytes},
    handler::Handler,
    http::{
        HeaderMap, HeaderValue, Request, StatusCode,
        header::{
            ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_MAX_AGE,
            ACCESS_CONTROL_REQUEST_METHOD, AUTHORIZATION, ORIGIN,
        },
    },
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{MethodFilter, MethodRouter},
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

mod decode;
#[cfg(test)]
mod tests;
mod validate;

use validate::*;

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
