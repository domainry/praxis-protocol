package praxisprotocol

import (
	"encoding/json"
	"os"
	"strings"
	"testing"
)

func accessScope() RelayRouteScope {
	return RelayRouteScope{
		TenantID: "tenant-a", UserID: "user-a", RuntimeID: "runtime-a", NodeID: "node-a",
		RouteID: "route-a", AuthorizationRevision: "revision-a",
	}
}

func TestWorkspaceAccessIsAttenuatedAndRouteBound(t *testing.T) {
	parent, err := IssueRuntimeAccess([]byte("root-secret"), 2_000_000)
	if err != nil {
		t.Fatal(err)
	}
	access, err := AttenuateWorkspaceAccess(parent, "workspace-a", WorkspaceAccessClientV1)
	if err != nil {
		t.Fatal(err)
	}
	verified, err := VerifyWorkspaceAccess([]byte("root-secret"), access, 1_000_000)
	if err != nil {
		t.Fatal(err)
	}
	if !WorkspaceRequestAllowed(verified, "POST", "/praxis/v1/workspaces/workspace-a/sessions/session-a/runs") {
		t.Fatal("rejected an allowed Workspace request")
	}
	for _, route := range [][3]string{{"GET", "POST", "coding-agent/models"}, {"POST", "GET", "sessions/session-a/model"}} {
		path := "/praxis/v1/workspaces/workspace-a/" + route[2]
		if !WorkspaceRequestAllowed(verified, route[0], path) || WorkspaceRequestAllowed(verified, route[1], path) || WorkspaceRequestAllowed(verified, route[0], "/praxis/v1/workspaces/workspace-b/"+route[2]) {
			t.Fatal(path)
		}
	}
	for _, request := range [][2]string{
		{"GET", "/praxis/v1/workspaces/workspace-b/sessions"},
		{"POST", "/praxis/v1/runtime/workspaces/command"},
		{"GET", "/praxis/v1/runtime/identity"},
		{"POST", "/praxis/v1/workspaces/workspace-a/approvals/approval-a/resolve"},
		{"DELETE", "/praxis/v1/workspaces/workspace-a/sessions/session-a"},
		{"GET", "/praxis/v1/workspaces/%77orkspace-a/sessions"},
	} {
		if WorkspaceRequestAllowed(verified, request[0], request[1]) {
			t.Fatalf("allowed %s %s", request[0], request[1])
		}
	}
}

func TestWorkspaceAccessRejectsTamperingExpiryAndParentUse(t *testing.T) {
	parent, _ := IssueRuntimeAccess([]byte("root-secret"), 2_000_000)
	access, _ := AttenuateWorkspaceAccess(parent, "workspace-a", WorkspaceAccessClientV1)
	if _, err := VerifyWorkspaceAccessToken([]byte("root-secret"), strings.Replace(access.Token, "workspace_client_v1", "workspace_admin", 1), 1_000_000); err == nil {
		t.Fatal("accepted a changed Workspace access profile")
	}
	changed := access
	changed.WorkspaceID = "workspace-b"
	if _, err := VerifyWorkspaceAccess([]byte("root-secret"), changed, 1_000_000); err == nil {
		t.Fatal("accepted a changed Workspace binding")
	}
	if _, err := VerifyWorkspaceAccess([]byte("wrong-secret"), access, 1_000_000); err == nil {
		t.Fatal("accepted the wrong Runtime root secret")
	}
	if _, err := VerifyWorkspaceAccess([]byte("root-secret"), access, 2_000_000); err == nil {
		t.Fatal("accepted expired Workspace access")
	}
	if _, err := VerifyWorkspaceAccessToken([]byte("root-secret"), parent.Token, 1_000_000); err == nil {
		t.Fatal("accepted parent Runtime access as Workspace access")
	}
}

func TestRelayFrameKeyIsScopeBoundAndSeparatedFromHTTPAccess(t *testing.T) {
	parent, _ := IssueRuntimeAccess([]byte("root-secret"), 2_000_000)
	first, err := DeriveRelayFrameKey(parent, accessScope())
	if err != nil {
		t.Fatal(err)
	}
	second, _ := DeriveRelayFrameKey(parent, accessScope())
	if first != second || first == parent.Token {
		t.Fatal("Relay Frame Key is not deterministic and separated")
	}
	other := accessScope()
	other.RouteID = "route-b"
	changed, _ := DeriveRelayFrameKey(parent, other)
	if first == changed {
		t.Fatal("Relay Frame Key is not route-bound")
	}
}

func TestRuntimeWorkspaceAccessMatchesCrossLanguageFixture(t *testing.T) {
	encoded, err := os.ReadFile("../fixtures/runtime-workspace-access-v2.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixture struct {
		Secret               string                 `json:"secret"`
		ExpiresAt            UnixMillis             `json:"expiresAt"`
		WorkspaceID          WorkspaceID            `json:"workspaceId"`
		Profile              WorkspaceAccessProfile `json:"profile"`
		Scope                RelayRouteScope        `json:"scope"`
		RuntimeAccessToken   string                 `json:"runtimeAccessToken"`
		WorkspaceAccessToken string                 `json:"workspaceAccessToken"`
		RelayFrameKey        string                 `json:"relayFrameKey"`
	}
	if err := json.Unmarshal(encoded, &fixture); err != nil {
		t.Fatal(err)
	}
	parent, err := IssueRuntimeAccess([]byte(fixture.Secret), fixture.ExpiresAt)
	if err != nil || parent.Token != fixture.RuntimeAccessToken {
		t.Fatalf("Runtime access fixture mismatch: %v", err)
	}
	access, err := AttenuateWorkspaceAccess(parent, fixture.WorkspaceID, fixture.Profile)
	if err != nil || access.Token != fixture.WorkspaceAccessToken {
		t.Fatalf("Workspace access fixture mismatch: %v", err)
	}
	frameKey, err := DeriveRelayFrameKey(parent, fixture.Scope)
	if err != nil || frameKey != fixture.RelayFrameKey {
		t.Fatalf("Relay Frame Key fixture mismatch: %v", err)
	}
}

func TestWorkspaceConnectionFormattingRedactsEveryCredential(t *testing.T) {
	connection := WorkspaceConnection{
		WorkspaceID: "workspace-a", RuntimeID: "runtime-a", NodeID: "node-a", Endpoint: "https://endpoint-secret.example",
		Access: WorkspaceAccess{WorkspaceID: "workspace-a", Profile: WorkspaceAccessClientV1, Token: "workspace-token-secret", ExpiresAt: 2_000_000},
		Relay:  &RelayClientProxyAccess{Endpoint: "https://relay.example", ConnectionTicket: "ticket-secret", FrameKey: "frame-key-secret"},
	}
	formatted := connection.String()
	for _, secret := range []string{"endpoint-secret", "workspace-token-secret", "ticket-secret", "frame-key-secret"} {
		if strings.Contains(formatted, secret) {
			t.Fatalf("Workspace connection formatting leaked %q: %s", secret, formatted)
		}
	}
}
