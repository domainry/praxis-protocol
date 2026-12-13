package managementhttp

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"
	"testing"

	protocol "github.com/domainry/praxis-protocol/go/v9"
)

func TestRegistryBindsPolicyToTransportSecurity(t *testing.T) {
	policy := mutationPolicy()
	registry, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}})
	if err != nil {
		t.Fatal(err)
	}
	if _, err := registry.Handler(); err == nil {
		t.Fatal("unbound registry was accepted")
	}
	if err := registry.Handle(policy.ID, http.HandlerFunc(func(response http.ResponseWriter, _ *http.Request) {
		response.WriteHeader(http.StatusNoContent)
	})); err != nil {
		t.Fatal(err)
	}
	handler, err := registry.Handler()
	if err != nil {
		t.Fatal(err)
	}

	request := httptest.NewRequest(http.MethodPost, policy.PathPattern, strings.NewReader(`{"name":"safe"}`))
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Authorization", "Bearer access-token")
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Idempotency-Key", "request-a")
	response := httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusNoContent || response.Header().Get("Access-Control-Allow-Origin") != "https://console.example.com" ||
		response.Header().Get("Access-Control-Allow-Credentials") != "" || response.Header().Get("X-Content-Type-Options") != "nosniff" {
		t.Fatalf("status=%d headers=%v", response.Code, response.Header())
	}

	request = httptest.NewRequest(http.MethodPost, policy.PathPattern, strings.NewReader(`{"name":"safe"}`))
	request.Header.Set("Authorization", "Bearer access-token")
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Idempotency-Key", "request-a")
	response = httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusForbidden || !strings.Contains(response.Body.String(), CodeOriginRequired) {
		t.Fatalf("status=%d body=%s", response.Code, response.Body.String())
	}
}

func TestRegistryPreflightUsesExactRoutePolicy(t *testing.T) {
	policy := mutationPolicy()
	registry, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}})
	if err != nil {
		t.Fatal(err)
	}
	if err := registry.Handle(policy.ID, http.HandlerFunc(func(http.ResponseWriter, *http.Request) {})); err != nil {
		t.Fatal(err)
	}
	handler, err := registry.Handler()
	if err != nil {
		t.Fatal(err)
	}
	request := httptest.NewRequest(http.MethodOptions, policy.PathPattern, nil)
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Access-Control-Request-Method", http.MethodPost)
	request.Header.Set("Access-Control-Request-Headers", "Idempotency-Key, Authorization, Content-Type")
	response := httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusNoContent || response.Header().Get("Access-Control-Allow-Headers") != "Authorization, Content-Type, Idempotency-Key" {
		t.Fatalf("status=%d headers=%v", response.Code, response.Header())
	}
}

func TestRegistrySupportsBodylessMutation(t *testing.T) {
	policy := mutationPolicy()
	policy.ID = "test.item.revoke"
	policy.PathPattern = "/api/test-management/v1/items/{itemID}/revoke"
	policy.ExactPermission.Action = "revoke"
	policy.Body = protocol.ManagementBodyPolicy{DTOPolicyID: "test.item.revoke.v1"}
	registry, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}})
	if err != nil {
		t.Fatal(err)
	}
	if err := registry.Handle(policy.ID, http.HandlerFunc(func(response http.ResponseWriter, _ *http.Request) {
		response.WriteHeader(http.StatusNoContent)
	})); err != nil {
		t.Fatal(err)
	}
	handler, err := registry.Handler()
	if err != nil {
		t.Fatal(err)
	}

	request := httptest.NewRequest(http.MethodPost, "/api/test-management/v1/items/item-a/revoke", nil)
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Authorization", "Bearer access-token")
	request.Header.Set("Idempotency-Key", "request-a")
	response := httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusNoContent {
		t.Fatalf("bodyless mutation status=%d body=%s", response.Code, response.Body.String())
	}

	request = httptest.NewRequest(http.MethodPost, "/api/test-management/v1/items/item-a/revoke", strings.NewReader(`{}`))
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Authorization", "Bearer access-token")
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Idempotency-Key", "request-a")
	response = httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusBadRequest || !strings.Contains(response.Body.String(), CodeRequestShapeInvalid) {
		t.Fatalf("bodyless mutation accepted body: status=%d body=%s", response.Code, response.Body.String())
	}

	request = httptest.NewRequest(http.MethodOptions, "/api/test-management/v1/items/item-a/revoke", nil)
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Access-Control-Request-Method", http.MethodPost)
	request.Header.Set("Access-Control-Request-Headers", "Authorization, Idempotency-Key")
	response = httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusNoContent || response.Header().Get("Access-Control-Allow-Headers") != "Authorization, Idempotency-Key" {
		t.Fatalf("bodyless preflight status=%d headers=%v", response.Code, response.Header())
	}
}

func TestCookiePolicyRequiresBoundCSRFVerifier(t *testing.T) {
	policy := mutationPolicy()
	header := "X-CSRF-Token"
	policy.CredentialMode = protocol.ManagementCredentialCookieSession
	policy.CORS.AllowCredentials = true
	policy.CSRF = protocol.ManagementCSRFSessionBoundToken
	policy.CSRFHeaderName = &header
	if _, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}}); err == nil {
		t.Fatal("cookie policy without CSRF verifier was accepted")
	}
	if _, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}, CSRFVerifier: csrfVerifierStub{}}); err != nil {
		t.Fatal(err)
	}
}

func TestManagementHTTPRequestFixtures(t *testing.T) {
	payload, err := os.ReadFile("../../fixtures/management-http-conformance-v2.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixtures struct {
		ContractVersion         string                                      `json:"contractVersion"`
		AcceptedCSRFToken       string                                      `json:"acceptedCsrfToken"`
		RequiredResponseHeaders [][2]string                                 `json:"requiredResponseHeaders"`
		Policies                []protocol.ManagementEndpointSecurityPolicy `json:"policies"`
		Cases                   []struct {
			Name             string      `json:"name"`
			Method           string      `json:"method"`
			Path             string      `json:"path"`
			Headers          [][2]string `json:"headers"`
			Body             string      `json:"body"`
			ExpectedStatus   int         `json:"expectedStatus"`
			ExpectedCode     string      `json:"expectedCode"`
			ExpectedHeaders  [][2]string `json:"expectedHeaders"`
			ForbiddenHeaders []string    `json:"forbiddenHeaders"`
		} `json:"cases"`
	}
	if err := protocol.DecodeStrict(payload, &fixtures); err != nil || fixtures.ContractVersion != "praxis-management-http-conformance-v2" {
		t.Fatalf("decode fixtures: %v", err)
	}
	registry, err := New(Config{
		Policies: fixtures.Policies,
		CSRFVerifier: fixtureCSRFVerifier{
			accepted: fixtures.AcceptedCSRFToken,
		},
	})
	if err != nil {
		t.Fatal(err)
	}
	strictHandler := http.HandlerFunc(func(response http.ResponseWriter, request *http.Request) {
		policy, exists := PolicyFromContext(request.Context())
		if !exists {
			writeDefaultRejection(response, Rejection{Status: http.StatusServiceUnavailable, Code: "management.registry_incomplete"})
			return
		}
		var input struct {
			Name string `json:"name"`
			Code string `json:"code"`
			URL  string `json:"url"`
		}
		if err := DecodeStrictJSON(request, policy, &input); err != nil {
			writeDefaultRejection(response, Rejection{Status: http.StatusBadRequest, Code: DecodeErrorCode(err)})
			return
		}
		response.WriteHeader(http.StatusNoContent)
	})
	for _, policy := range fixtures.Policies {
		if err := registry.Handle(policy.ID, strictHandler); err != nil {
			t.Fatal(err)
		}
	}
	handler, err := registry.Handler()
	if err != nil {
		t.Fatal(err)
	}
	for _, fixture := range fixtures.Cases {
		t.Run(fixture.Name, func(t *testing.T) {
			request := httptest.NewRequest(fixture.Method, fixture.Path, strings.NewReader(fixture.Body))
			for _, header := range fixture.Headers {
				request.Header.Add(header[0], header[1])
			}
			response := httptest.NewRecorder()
			handler.ServeHTTP(response, request)
			if response.Code != fixture.ExpectedStatus {
				t.Fatalf("status=%d body=%s", response.Code, response.Body.String())
			}
			assertFixtureResponseCode(t, response.Body.Bytes(), fixture.ExpectedCode)
			assertFixtureHeaders(t, response.Header(), fixtures.RequiredResponseHeaders)
			assertFixtureHeaders(t, response.Header(), fixture.ExpectedHeaders)
			for _, name := range fixture.ForbiddenHeaders {
				if response.Header().Get(name) != "" {
					t.Fatalf("forbidden response header %s=%q", name, response.Header().Get(name))
				}
			}
		})
	}
}

func assertFixtureResponseCode(t *testing.T, body []byte, expected string) {
	t.Helper()
	if expected == "" {
		if len(body) != 0 {
			t.Fatalf("unexpected response body %q", body)
		}
		return
	}
	var response map[string]string
	if err := json.Unmarshal(body, &response); err != nil || len(response) != 1 || response["error"] != expected {
		t.Fatalf("response body=%q expected error=%q", body, expected)
	}
}

func assertFixtureHeaders(t *testing.T, header http.Header, expected [][2]string) {
	t.Helper()
	for _, item := range expected {
		if actual := header.Get(item[0]); actual != item[1] {
			t.Fatalf("response header %s=%q expected %q", item[0], actual, item[1])
		}
	}
}

type fixtureCSRFVerifier struct {
	accepted string
}

func (verifier fixtureCSRFVerifier) VerifyManagementCSRF(
	_ *http.Request,
	_ protocol.ManagementEndpointSecurityPolicy,
	value string,
) bool {
	return value == verifier.accepted
}

type csrfVerifierStub struct{}

func (csrfVerifierStub) VerifyManagementCSRF(*http.Request, protocol.ManagementEndpointSecurityPolicy, string) bool {
	return true
}

func mutationPolicy() protocol.ManagementEndpointSecurityPolicy {
	contentType := "application/json"
	return protocol.ManagementEndpointSecurityPolicy{
		ContractVersion: protocol.ManagementEndpointSecurityContractVersion,
		ID:              "test.item.create",
		Kind:            protocol.ManagementEndpointWrite,
		Method:          protocol.ManagementMethodPost,
		PathPattern:     "/api/test-management/v1/items",
		Audience:        "praxis-test",
		ExactPermission: protocol.ManagementPermission{Resource: "test.item", Action: "create"},
		Assurance:       protocol.ManagementAssurancePolicy{MinimumACR: "identity.authenticated", ReauthorizationRequired: true},
		CredentialMode:  protocol.ManagementCredentialBearerOnly,
		CORS: protocol.ManagementCORSPolicy{
			Mode: protocol.ManagementCORSExactOrigins, AllowedOrigins: []string{"https://console.example.com"}, RequireOrigin: true,
		},
		CSRF:                   protocol.ManagementCSRFNotApplicableBearerOnly,
		AllowedQueryParameters: []string{},
		Body: protocol.ManagementBodyPolicy{
			MaximumBytes: 4096, ContentType: &contentType, StrictJSON: true, DTOPolicyID: "test.item.create.v1",
			Fields: []protocol.ManagementFieldPolicy{{
				JSONPointer: "/name", Kind: protocol.ManagementContentPlainText, Required: true, MinimumBytes: 1, MaximumBytes: 160,
			}},
		},
		Idempotency: protocol.ManagementIdempotencyRequired,
		RateLimit:   protocol.ManagementRateLimitPolicy{MaximumRequests: 30, WindowSeconds: 60},
		Audit:       protocol.ManagementAuditPolicy{SuccessEvent: "test.item.created", RejectionEvent: "test.management.rejected"},
	}
}
