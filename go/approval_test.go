package praxisprotocol

import (
	"encoding/json"
	"errors"
	"os"
	"testing"
)

type trustedApprovalSigningFixture struct {
	Challenge       TrustedApprovalChallenge `json:"challenge"`
	ExpectedPayload string                   `json:"expectedPayload"`
}

type toolRequestFactFixture struct {
	Payload                string          `json:"payload"`
	Fact                   ToolRequestFact `json:"fact"`
	ExpectedPayloadDigest  string          `json:"expectedPayloadDigest"`
	ExpectedSigningPayload string          `json:"expectedSigningPayload"`
	ExpectedRequestDigest  string          `json:"expectedRequestDigest"`
}

func loadToolRequestFactFixture(t *testing.T) toolRequestFactFixture {
	t.Helper()
	content, err := os.ReadFile("../fixtures/tool-request-fact-v1.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixture toolRequestFactFixture
	if err := DecodeStrict(content, &fixture); err != nil {
		t.Fatal(err)
	}
	return fixture
}

func TestToolRequestFactMatchesCrossLanguageFixture(t *testing.T) {
	fixture := loadToolRequestFactFixture(t)
	if digest := ToolRequestPayloadDigest([]byte(fixture.Payload)); digest != fixture.ExpectedPayloadDigest {
		t.Fatalf("unexpected payload digest: %s", digest)
	}
	payload, err := ToolRequestFactSigningPayload(fixture.Fact)
	if err != nil {
		t.Fatal(err)
	}
	if string(payload) != fixture.ExpectedSigningPayload {
		t.Fatalf("unexpected signing payload: %q", payload)
	}
	digest, err := ToolRequestFactDigest(fixture.Fact)
	if err != nil {
		t.Fatal(err)
	}
	if digest != fixture.ExpectedRequestDigest {
		t.Fatalf("unexpected request digest: %s", digest)
	}
	if err := ValidateToolRequestFact(fixture.Fact); err != nil {
		t.Fatal(err)
	}
}

func TestToolRequestFactRejectsTamperingAndUnboundedLifetime(t *testing.T) {
	fixture := loadToolRequestFactFixture(t)
	fact := fixture.Fact
	fact.Capability = ToolCapabilityWorkspaceRead
	if err := ValidateToolRequestFact(fact); !errors.Is(err, ErrInvalidWireValue) {
		t.Fatal("tampered capability was accepted")
	}
	fact = fixture.Fact
	fact.ExpiresAt = fact.RequestedAt + maximumToolRequestTTLMillis + 1
	if _, err := ToolRequestFactDigest(fact); !errors.Is(err, ErrInvalidWireValue) {
		t.Fatal("unbounded tool request lifetime was accepted")
	}
	fact = fixture.Fact
	fact.PayloadDigest = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
	if _, err := ToolRequestFactDigest(fact); !errors.Is(err, ErrInvalidWireValue) {
		t.Fatal("non-canonical payload digest was accepted")
	}
}

func trustedApprovalFixture(t *testing.T) trustedApprovalSigningFixture {
	t.Helper()
	content, err := os.ReadFile("../fixtures/trusted-approval-signing-v2.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixture trustedApprovalSigningFixture
	if err := DecodeStrict(content, &fixture); err != nil {
		t.Fatal(err)
	}
	return fixture
}

func TestApprovalAuthorityRejectsUnknownFields(t *testing.T) {
	data := []byte(`{"kind":"trusted_device","authority":{"tenantId":"tenant-a","userId":"user-a","deviceId":"device-a","authorizationRevision":"revision-a","deviceKeyFingerprint":"fingerprint-a","policyRevision":"policy-a","role":"admin"}}`)
	var authority ApprovalDecisionAuthority
	if err := json.Unmarshal(data, &authority); err == nil {
		t.Fatal("trusted device authority accepted an unknown role field")
	}
}

func TestTrustedApprovalSigningPayloadContainsNoIdentity(t *testing.T) {
	payload, err := TrustedApprovalSigningPayload(TrustedApprovalChallenge{
		ChallengeID: "challenge-a", ApprovalID: "approval-a", WorkspaceID: "workspace-a",
		RunID: "run-a", ToolRequestDigest: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", PolicyRevision: "policy-a",
		Decision: ApprovalApprove, IssuedAt: 1, ExpiresAt: 2,
	})
	if err != nil {
		t.Fatal(err)
	}
	if string(payload) == "" || json.Valid(payload) {
		t.Fatalf("signing payload must include domain separation: %q", payload)
	}
	for _, forbidden := range []string{"tenantId", "userId", "authorizationRevision"} {
		if contains := string(payload); len(contains) > 0 && indexString(contains, forbidden) >= 0 {
			t.Fatalf("signing payload leaked %s", forbidden)
		}
	}
}

func TestTrustedApprovalSigningPayloadMatchesCrossLanguageFixture(t *testing.T) {
	fixture := trustedApprovalFixture(t)
	payload, err := TrustedApprovalSigningPayload(fixture.Challenge)
	if err != nil {
		t.Fatal(err)
	}
	if string(payload) != fixture.ExpectedPayload {
		t.Fatalf("unexpected trusted approval signing payload: %q", payload)
	}
}

func TestTrustedApprovalSigningPayloadRejectsAmbiguousOrUnboundedChallenges(t *testing.T) {
	fixture := trustedApprovalFixture(t)
	cases := []TrustedApprovalChallenge{fixture.Challenge, fixture.Challenge, fixture.Challenge}
	cases[0].ToolRequestDigest = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
	cases[1].ExpiresAt = cases[1].IssuedAt + maximumTrustedApprovalTTLMillis + 1
	cases[2].PolicyRevision = "policy revision"
	for _, challenge := range cases {
		if _, err := TrustedApprovalSigningPayload(challenge); !errors.Is(err, ErrInvalidWireValue) {
			t.Fatalf("invalid challenge was accepted: %+v", challenge)
		}
	}
}

func indexString(value, target string) int {
	for index := 0; index+len(target) <= len(value); index++ {
		if value[index:index+len(target)] == target {
			return index
		}
	}
	return -1
}
