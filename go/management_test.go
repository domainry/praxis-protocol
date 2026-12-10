package praxisprotocol

import (
	"os"
	"testing"
)

func managementPolicyFixture() ManagementEndpointSecurityPolicy {
	contentType := "application/json"
	return ManagementEndpointSecurityPolicy{
		ContractVersion: ManagementEndpointSecurityContractVersion,
		ID:              "secret.tenant.create", Kind: ManagementEndpointWrite, Method: ManagementMethodPost,
		PathPattern: "/api/secret-management/v1/tenant-secrets", Audience: "praxis-secret",
		ExactPermission: ManagementPermission{Resource: "secret", Action: "manage_tenant"},
		Assurance:       ManagementAssurancePolicy{MinimumACR: "urn:praxis:acr:1", ReauthorizationRequired: true},
		CredentialMode:  ManagementCredentialBearerOnly,
		CORS:            ManagementCORSPolicy{Mode: ManagementCORSExactOrigins, AllowedOrigins: []string{"https://console.example.com"}, RequireOrigin: true},
		CSRF:            ManagementCSRFNotApplicableBearerOnly,
		Body: ManagementBodyPolicy{
			MaximumBytes: 96 << 10, ContentType: &contentType, StrictJSON: true, DTOPolicyID: "secret.tenant.create.v1",
			Fields: []ManagementFieldPolicy{{JSONPointer: "/name", Kind: ManagementContentPlainText, Required: true, MinimumBytes: 1, MaximumBytes: 160}},
		},
		Idempotency: ManagementIdempotencyRequired,
		RateLimit:   ManagementRateLimitPolicy{MaximumRequests: 30, WindowSeconds: 60},
		Audit:       ManagementAuditPolicy{SuccessEvent: "secret.tenant.created", RejectionEvent: "secret.management.rejected"},
	}
}

func TestManagementEndpointSecurityPolicyValidation(t *testing.T) {
	value := managementPolicyFixture()
	if err := value.Validate(); err != nil {
		t.Fatalf("valid policy: %v", err)
	}
	value.Idempotency = ManagementIdempotencyNotApplicable
	if err := value.Validate(); err == nil || err.Error() != "management mutation idempotency is required" {
		t.Fatalf("missing idempotency error=%v", err)
	}
}

func TestManagementCodePolicyDoesNotApplyURLOrPlainTextRules(t *testing.T) {
	value := managementPolicyFixture()
	value.Body.Fields[0].Kind = ManagementContentCode
	if err := value.Validate(); err != nil {
		t.Fatalf("code policy: %v", err)
	}
	value.Body.Fields[0].AllowedSchemes = []string{"https"}
	if err := value.Validate(); err == nil {
		t.Fatal("code policy accepted URL rules")
	}
}

func TestManagementArrayWildcardFieldPointerIsValid(t *testing.T) {
	value := managementPolicyFixture()
	value.Body.Fields[0].JSONPointer = "/rules/*/name"
	if err := value.Validate(); err != nil {
		t.Fatalf("wildcard field policy: %v", err)
	}
	value.Body.Fields[0].JSONPointer = "/rules/*/condition/**"
	if err := value.Validate(); err != nil {
		t.Fatalf("recursive field policy: %v", err)
	}
	value.Body.Fields[0].JSONPointer = "/rules/**/condition"
	if err := value.Validate(); err == nil {
		t.Fatal("invalid wildcard field policy was accepted")
	}
}

func TestManagementPolicyRegistryRejectsDuplicateRouteOwnership(t *testing.T) {
	first := managementPolicyFixture()
	second := managementPolicyFixture()
	second.ID = "secret.tenant.create.other"
	err := (ManagementSecurityAPISchema{Policies: []ManagementEndpointSecurityPolicy{first, second}}).Validate()
	if err == nil || err.Error() != "management endpoint route policy is duplicated" {
		t.Fatalf("duplicate route error=%v", err)
	}
}

func TestManagementPolicySharedFixtures(t *testing.T) {
	payload, err := os.ReadFile("../fixtures/management-security-policy-v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixtures struct {
		ContractVersion string `json:"contractVersion"`
		Cases           []struct {
			Name   string                           `json:"name"`
			Valid  bool                             `json:"valid"`
			Policy ManagementEndpointSecurityPolicy `json:"policy"`
		} `json:"cases"`
	}
	if err := DecodeStrict(payload, &fixtures); err != nil || fixtures.ContractVersion != "praxis-management-security-policy-fixtures-v1" {
		t.Fatalf("decode shared fixtures: %v", err)
	}
	for _, fixture := range fixtures.Cases {
		err := fixture.Policy.Validate()
		if (err == nil) != fixture.Valid {
			t.Errorf("%s valid=%v error=%v", fixture.Name, fixture.Valid, err)
		}
	}
}
