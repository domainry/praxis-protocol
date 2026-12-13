use super::decode::validate_json_body;
use super::*;
use crate::{ManagementContentKind, ManagementFieldPolicy};
use axum::body::to_bytes;
use axum::http::Method;
use axum::http::header::CONTENT_LENGTH;
use serde::Deserialize;
use serde_json::Value;
use tower::ServiceExt;

async fn accepted() -> StatusCode {
    StatusCode::NO_CONTENT
}

struct FixtureCsrfVerifier {
    accepted: String,
}

impl ManagementCsrfVerifier for FixtureCsrfVerifier {
    fn verify(
        &self,
        _request: &Request<Body>,
        _policy: &ManagementEndpointSecurityPolicy,
        header_value: &str,
    ) -> bool {
        header_value == self.accepted
    }
}

#[tokio::test]
async fn shared_request_fixtures_match_axum_execution() {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct Fixtures {
        contract_version: String,
        accepted_csrf_token: String,
        required_response_headers: Vec<[String; 2]>,
        policies: Vec<ManagementEndpointSecurityPolicy>,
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
        expected_headers: Vec<[String; 2]>,
        forbidden_headers: Vec<String>,
    }
    let fixtures: Fixtures = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/management-http-conformance-v2.json"
    )))
    .unwrap();
    assert_eq!(
        fixtures.contract_version,
        "praxis-management-http-conformance-v2"
    );
    let hooks = ManagementHttpHooks::default().with_csrf_verifier(Arc::new(FixtureCsrfVerifier {
        accepted: fixtures.accepted_csrf_token.clone(),
    }));
    let mut builder = ManagementRouter::<()>::new(fixtures.policies.clone(), hooks).unwrap();
    for policy in &fixtures.policies {
        builder = builder.bind(&policy.id, accepted).unwrap();
    }
    let app: Router = builder.finish().unwrap();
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
        assert_fixture_headers(
            response.headers(),
            &fixtures.required_response_headers,
            &fixture.name,
        );
        assert_fixture_headers(response.headers(), &fixture.expected_headers, &fixture.name);
        for name in &fixture.forbidden_headers {
            assert!(
                response.headers().get(name).is_none(),
                "{} unexpected response header {}={:?}",
                fixture.name,
                name,
                response.headers().get(name)
            );
        }
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        assert_eq!(status.as_u16(), fixture.expected_status, "{}", fixture.name);
        if fixture.expected_code.is_empty() {
            assert!(body.is_empty(), "{} unexpected response body", fixture.name);
        } else {
            let actual: Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(
                actual,
                serde_json::json!({"error": fixture.expected_code}),
                "{}",
                fixture.name
            );
        }
    }
}

fn assert_fixture_headers(headers: &HeaderMap, expected: &[[String; 2]], name: &str) {
    for [header_name, expected_value] in expected {
        let actual = headers
            .get(header_name)
            .and_then(|value| value.to_str().ok());
        assert_eq!(
            actual,
            Some(expected_value.as_str()),
            "{name} {header_name}"
        );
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
