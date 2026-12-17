use crate::{
    RelayRouteScope, RuntimeAccess, UnixMillis, WorkspaceAccess, WorkspaceAccessProfile,
    WorkspaceId,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use thiserror::Error;

const ROOT_TOKEN_VERSION: &str = "v1";
const ROOT_TOKEN_CONTEXT: &str = "praxis-runtime-access-v1";
const WORKSPACE_TOKEN_VERSION: &str = "v2";
const WORKSPACE_TOKEN_CONTEXT: &[u8] = b"praxis-runtime-workspace-access-v2\0";
const RELAY_FRAME_KEY_CONTEXT: &[u8] = b"praxis-relay-frame-key-v2\0";
const RELAY_FRAME_KEY_VERSION: &str = "rfk2";
const MAX_SECRET_BYTES: usize = 4096;
const MAX_TOKEN_BYTES: usize = 16 * 1024;
const MAX_IDENTIFIER_BYTES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("Runtime access capability is invalid")]
pub struct RuntimeAccessCapabilityError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedWorkspaceAccess {
    pub workspace_id: WorkspaceId,
    pub profile: WorkspaceAccessProfile,
    pub expires_at: UnixMillis,
}

pub fn issue_runtime_access(
    secret: &str,
    expires_at: UnixMillis,
) -> Result<RuntimeAccess, RuntimeAccessCapabilityError> {
    if secret.is_empty() || secret.len() > MAX_SECRET_BYTES || expires_at.0 <= 0 {
        return Err(RuntimeAccessCapabilityError);
    }
    let expires = expires_at.0.to_string();
    let message = format!("{ROOT_TOKEN_CONTEXT}:{ROOT_TOKEN_VERSION}:{expires}");
    let signature = sign(secret.as_bytes(), message.as_bytes())?;
    Ok(RuntimeAccess {
        token: format!("{ROOT_TOKEN_VERSION}.{expires}.{signature}"),
        expires_at,
    })
}

pub fn attenuate_workspace_access(
    parent: &RuntimeAccess,
    workspace_id: WorkspaceId,
    profile: WorkspaceAccessProfile,
) -> Result<WorkspaceAccess, RuntimeAccessCapabilityError> {
    validate_parent(parent)?;
    validate_identifier(&workspace_id.0)?;
    let workspace = URL_SAFE_NO_PAD.encode(workspace_id.0.as_bytes());
    let expires = parent.expires_at.0.to_string();
    let profile_value = profile_value(profile);
    let message = workspace_token_message(&expires, &workspace_id.0, profile_value)?;
    let signature = sign(parent.token.as_bytes(), &message)?;
    Ok(WorkspaceAccess {
        workspace_id,
        profile,
        token: format!(
            "{WORKSPACE_TOKEN_VERSION}.{expires}.{workspace}.{profile_value}.{signature}"
        ),
        expires_at: parent.expires_at,
    })
}

pub fn verify_workspace_access(
    secret: &str,
    access: &WorkspaceAccess,
    now: UnixMillis,
) -> Result<VerifiedWorkspaceAccess, RuntimeAccessCapabilityError> {
    let verified = verify_workspace_access_token(secret, &access.token, now)?;
    if verified.workspace_id != access.workspace_id
        || verified.profile != access.profile
        || verified.expires_at != access.expires_at
    {
        return Err(RuntimeAccessCapabilityError);
    }
    Ok(verified)
}

pub fn verify_workspace_access_token(
    secret: &str,
    token: &str,
    now: UnixMillis,
) -> Result<VerifiedWorkspaceAccess, RuntimeAccessCapabilityError> {
    if secret.is_empty()
        || secret.len() > MAX_SECRET_BYTES
        || token.is_empty()
        || token.len() > MAX_TOKEN_BYTES
    {
        return Err(RuntimeAccessCapabilityError);
    }
    let mut parts = token.split('.');
    let (Some(version), Some(expires), Some(workspace), Some(profile), Some(signature), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return Err(RuntimeAccessCapabilityError);
    };
    if version != WORKSPACE_TOKEN_VERSION {
        return Err(RuntimeAccessCapabilityError);
    }
    let expires_at = parse_millis(expires)?;
    if expires_at.0 <= now.0 {
        return Err(RuntimeAccessCapabilityError);
    }
    let workspace_bytes = decode_canonical(workspace)?;
    let workspace_id =
        String::from_utf8(workspace_bytes).map_err(|_| RuntimeAccessCapabilityError)?;
    validate_identifier(&workspace_id)?;
    let profile = parse_profile(profile)?;
    let root = issue_runtime_access(secret, expires_at)?;
    let message = workspace_token_message(expires, &workspace_id, profile_value(profile))?;
    verify(&root.token, &message, signature)?;
    Ok(VerifiedWorkspaceAccess {
        workspace_id: WorkspaceId(workspace_id),
        profile,
        expires_at,
    })
}

pub fn workspace_request_allowed(
    access: &VerifiedWorkspaceAccess,
    method: &str,
    path: &str,
) -> bool {
    if access.profile != WorkspaceAccessProfile::WorkspaceClientV1
        || !matches!(method, "GET" | "POST")
        || path.is_empty()
        || path.len() > 4096
        || path.contains('%')
        || path.contains('\\')
        || path.contains("//")
        || path.contains('?')
        || path.contains('#')
    {
        return false;
    }
    let segments = path
        .strip_prefix('/')
        .map(|value| value.split('/').collect::<Vec<_>>());
    let Some(segments) = segments else {
        return false;
    };
    if segments.len() < 5
        || segments[..3] != ["praxis", "v1", "workspaces"]
        || segments[3] != access.workspace_id.0
        || segments.iter().any(|segment| !valid_path_segment(segment))
    {
        return false;
    }
    let route = &segments[4..];
    match route {
        ["sessions"] => matches!(method, "GET" | "POST"),
        ["sessions", session] => method == "GET" && valid_identifier_value(session),
        ["sessions", session, "revision"] => method == "GET" && valid_identifier_value(session),
        ["coding-agent", "models"] => method == "GET",
        ["sessions", session, "model" | "runs"] => {
            method == "POST" && valid_identifier_value(session)
        }
        ["sessions", session, "runs", run] => {
            method == "GET" && valid_identifier_value(session) && valid_identifier_value(run)
        }
        ["sessions", session, "runs", run, action] => {
            valid_identifier_value(session)
                && valid_identifier_value(run)
                && matches!(
                    (*action, method),
                    ("execution-evidence", "GET") | ("steer", "POST") | ("stop", "POST")
                )
        }
        ["events"]
        | ["events", "stream"]
        | ["files"]
        | ["file"]
        | ["diff"]
        | ["git"]
        | ["pull-request"] => method == "GET",
        ["coding-agent", "authentication"] => matches!(method, "GET" | "POST"),
        ["coding-agent", "authentication", "callback"] => method == "POST",
        _ => false,
    }
}

pub fn derive_relay_frame_key(
    parent: &RuntimeAccess,
    scope: &RelayRouteScope,
) -> Result<String, RuntimeAccessCapabilityError> {
    validate_parent(parent)?;
    for value in [
        scope.tenant_id.as_str(),
        scope.user_id.as_str(),
        scope.runtime_id.0.as_str(),
        scope.node_id.0.as_str(),
        scope.route_id.as_str(),
        scope.authorization_revision.as_str(),
    ] {
        validate_identifier(value)?;
    }
    let expires = parent.expires_at.0.to_string();
    let mut message = Vec::with_capacity(256);
    message.extend_from_slice(RELAY_FRAME_KEY_CONTEXT);
    for field in [
        scope.tenant_id.as_str(),
        scope.user_id.as_str(),
        scope.runtime_id.0.as_str(),
        scope.node_id.0.as_str(),
        scope.route_id.as_str(),
        scope.authorization_revision.as_str(),
        expires.as_str(),
    ] {
        append_field(&mut message, field)?;
    }
    let signature = sign(parent.token.as_bytes(), &message)?;
    Ok(format!("{RELAY_FRAME_KEY_VERSION}.{expires}.{signature}"))
}

fn validate_parent(parent: &RuntimeAccess) -> Result<(), RuntimeAccessCapabilityError> {
    if parent.token.is_empty() || parent.token.len() > MAX_TOKEN_BYTES || parent.expires_at.0 <= 0 {
        return Err(RuntimeAccessCapabilityError);
    }
    let mut parts = parent.token.split('.');
    let (Some(version), Some(expires), Some(signature), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(RuntimeAccessCapabilityError);
    };
    if version != ROOT_TOKEN_VERSION
        || parse_millis(expires)? != parent.expires_at
        || decode_canonical(signature)?.len() != 32
    {
        return Err(RuntimeAccessCapabilityError);
    }
    Ok(())
}

fn workspace_token_message(
    expires: &str,
    workspace_id: &str,
    profile: &str,
) -> Result<Vec<u8>, RuntimeAccessCapabilityError> {
    let mut message = Vec::with_capacity(128);
    message.extend_from_slice(WORKSPACE_TOKEN_CONTEXT);
    for field in [expires, workspace_id, profile] {
        append_field(&mut message, field)?;
    }
    Ok(message)
}

fn append_field(message: &mut Vec<u8>, value: &str) -> Result<(), RuntimeAccessCapabilityError> {
    let length = u32::try_from(value.len()).map_err(|_| RuntimeAccessCapabilityError)?;
    message.extend_from_slice(&length.to_be_bytes());
    message.extend_from_slice(value.as_bytes());
    Ok(())
}

fn sign(key: &[u8], message: &[u8]) -> Result<String, RuntimeAccessCapabilityError> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| RuntimeAccessCapabilityError)?;
    mac.update(message);
    Ok(URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes()))
}

fn verify(key: &str, message: &[u8], signature: &str) -> Result<(), RuntimeAccessCapabilityError> {
    let signature = decode_canonical(signature)?;
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).map_err(|_| RuntimeAccessCapabilityError)?;
    mac.update(message);
    mac.verify_slice(&signature)
        .map_err(|_| RuntimeAccessCapabilityError)
}

fn decode_canonical(value: &str) -> Result<Vec<u8>, RuntimeAccessCapabilityError> {
    let decoded = URL_SAFE_NO_PAD
        .decode(value.as_bytes())
        .map_err(|_| RuntimeAccessCapabilityError)?;
    if URL_SAFE_NO_PAD.encode(&decoded) != value {
        return Err(RuntimeAccessCapabilityError);
    }
    Ok(decoded)
}

fn parse_millis(value: &str) -> Result<UnixMillis, RuntimeAccessCapabilityError> {
    let parsed = value
        .parse::<i64>()
        .map_err(|_| RuntimeAccessCapabilityError)?;
    if parsed <= 0 || parsed.to_string() != value {
        return Err(RuntimeAccessCapabilityError);
    }
    Ok(UnixMillis(parsed))
}

fn profile_value(profile: WorkspaceAccessProfile) -> &'static str {
    match profile {
        WorkspaceAccessProfile::WorkspaceClientV1 => "workspace_client_v1",
    }
}

fn parse_profile(value: &str) -> Result<WorkspaceAccessProfile, RuntimeAccessCapabilityError> {
    match value {
        "workspace_client_v1" => Ok(WorkspaceAccessProfile::WorkspaceClientV1),
        _ => Err(RuntimeAccessCapabilityError),
    }
}

fn validate_identifier(value: &str) -> Result<(), RuntimeAccessCapabilityError> {
    if valid_identifier_value(value) {
        Ok(())
    } else {
        Err(RuntimeAccessCapabilityError)
    }
}

fn valid_identifier_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_IDENTIFIER_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

fn valid_path_segment(value: &&str) -> bool {
    valid_identifier_value(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NodeId, RuntimeId};
    use serde::Deserialize;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct AccessFixture {
        secret: String,
        expires_at: i64,
        workspace_id: String,
        profile: String,
        scope: RelayRouteScope,
        runtime_access_token: String,
        workspace_access_token: String,
        relay_frame_key: String,
    }

    fn scope() -> RelayRouteScope {
        RelayRouteScope {
            tenant_id: "tenant-a".to_owned(),
            user_id: "user-a".to_owned(),
            runtime_id: RuntimeId("runtime-a".to_owned()),
            node_id: NodeId("node-a".to_owned()),
            route_id: "route-a".to_owned(),
            authorization_revision: "revision-a".to_owned(),
        }
    }

    #[test]
    fn workspace_access_is_attenuated_and_route_bound() {
        let parent = issue_runtime_access("root-secret", UnixMillis(2_000_000)).unwrap();
        let access = attenuate_workspace_access(
            &parent,
            WorkspaceId("workspace-a".to_owned()),
            WorkspaceAccessProfile::WorkspaceClientV1,
        )
        .unwrap();
        let verified =
            verify_workspace_access("root-secret", &access, UnixMillis(1_000_000)).unwrap();

        assert!(workspace_request_allowed(
            &verified,
            "POST",
            "/praxis/v1/workspaces/workspace-a/sessions/session-a/runs"
        ));
        for (method, path) in [
            ("GET", "coding-agent/models"),
            ("POST", "sessions/session-a/model"),
        ] {
            let url = format!("/praxis/v1/workspaces/workspace-a/{path}");
            assert!(workspace_request_allowed(&verified, method, &url));
            assert!(!workspace_request_allowed(
                &verified,
                if method == "GET" { "POST" } else { "GET" },
                &url
            ));
            assert!(!workspace_request_allowed(
                &verified,
                method,
                &url.replace("workspace-a", "workspace-b")
            ));
        }
        for (method, path) in [
            ("GET", "/praxis/v1/workspaces/workspace-b/sessions"),
            ("POST", "/praxis/v1/runtime/workspaces/command"),
            ("GET", "/praxis/v1/runtime/identity"),
            (
                "POST",
                "/praxis/v1/workspaces/workspace-a/approvals/approval-a/resolve",
            ),
            (
                "DELETE",
                "/praxis/v1/workspaces/workspace-a/sessions/session-a",
            ),
            ("GET", "/praxis/v1/workspaces/%77orkspace-a/sessions"),
        ] {
            assert!(!workspace_request_allowed(&verified, method, path));
        }
    }

    #[test]
    fn workspace_access_rejects_tampering_expiry_and_parent_use() {
        let parent = issue_runtime_access("root-secret", UnixMillis(2_000_000)).unwrap();
        let access = attenuate_workspace_access(
            &parent,
            WorkspaceId("workspace-a".to_owned()),
            WorkspaceAccessProfile::WorkspaceClientV1,
        )
        .unwrap();
        assert!(
            verify_workspace_access_token(
                "root-secret",
                &access
                    .token
                    .replace("workspace_client_v1", "workspace_admin"),
                UnixMillis(1_000_000)
            )
            .is_err()
        );
        assert!(
            verify_workspace_access(
                "root-secret",
                &WorkspaceAccess {
                    workspace_id: WorkspaceId("workspace-b".to_owned()),
                    ..access.clone()
                },
                UnixMillis(1_000_000)
            )
            .is_err()
        );
        assert!(verify_workspace_access("wrong-secret", &access, UnixMillis(1_000_000)).is_err());
        assert!(verify_workspace_access("root-secret", &access, UnixMillis(2_000_000)).is_err());
        assert!(
            verify_workspace_access_token("root-secret", &parent.token, UnixMillis(1_000_000))
                .is_err()
        );
    }

    #[test]
    fn relay_frame_key_is_scope_bound_and_not_the_http_token() {
        let parent = issue_runtime_access("root-secret", UnixMillis(2_000_000)).unwrap();
        let first = derive_relay_frame_key(&parent, &scope()).unwrap();
        let second = derive_relay_frame_key(&parent, &scope()).unwrap();
        assert_eq!(first, second);
        assert_ne!(first, parent.token);
        let mut other = scope();
        other.route_id = "route-b".to_owned();
        assert_ne!(first, derive_relay_frame_key(&parent, &other).unwrap());
    }

    #[test]
    fn runtime_workspace_access_matches_cross_language_fixture() {
        let fixture: AccessFixture =
            serde_json::from_str(include_str!("../fixtures/runtime-workspace-access-v2.json"))
                .unwrap();
        assert_eq!(fixture.profile, "workspace_client_v1");
        let parent = issue_runtime_access(&fixture.secret, UnixMillis(fixture.expires_at)).unwrap();
        assert_eq!(parent.token, fixture.runtime_access_token);
        let access = attenuate_workspace_access(
            &parent,
            WorkspaceId(fixture.workspace_id),
            WorkspaceAccessProfile::WorkspaceClientV1,
        )
        .unwrap();
        assert_eq!(access.token, fixture.workspace_access_token);
        assert_eq!(
            derive_relay_frame_key(&parent, &fixture.scope).unwrap(),
            fixture.relay_frame_key
        );
    }
}
