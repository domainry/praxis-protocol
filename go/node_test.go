package praxisprotocol

import (
	"encoding/json"
	"fmt"
	"strings"
	"testing"
)

func TestNodeAuthenticationFormattingRedactsProofs(t *testing.T) {
	authentication := NodeAuthentication{IssuedAt: 1, Signature: "node-signature"}
	enrollment := NodeEnrollmentAuthentication{IssuedAt: 1, MAC: "enrollment-mac"}
	formatted := fmt.Sprintf("%+v %#v %+v %#v", authentication, authentication, enrollment, enrollment)
	if strings.Contains(formatted, authentication.Signature) || strings.Contains(formatted, enrollment.MAC) || !strings.Contains(formatted, "[redacted]") {
		t.Fatalf("Node authentication formatting leaked proof material: %s", formatted)
	}
}

func TestNodeSigningPayloadUsesRustWireOrderAndDomain(t *testing.T) {
	requiresSession := false
	request := RegisterNodeRequest{
		NodeID:      "node-a",
		DisplayName: "Node A",
		PublicKey:   "public-key",
		Placement: NodePlacement{
			Kind: "local", RequiresUserSession: &requiresSession,
		},
		Capabilities: NodeCapabilities{
			OperatingSystem: OperatingSystemLinux, Architecture: CPUArchitectureX8664,
			RuntimeDrivers: []RuntimeDriverKind{RuntimeDriverDocker},
			Resources: NodeResources{
				CPUTotalMillis: 1000, CPUAvailableMillis: 500, MemoryTotalBytes: 2048,
				MemoryAvailableBytes: 1024, DiskTotalBytes: 4096, DiskAvailableBytes: 2048,
			},
			MaxActiveRuntimes: 1, SupportsPersistentVolumes: true, Labels: map[string]string{},
		},
		ProtocolVersion: CurrentProtocolVersion(),
		Authentication:  &NodeAuthentication{IssuedAt: 123, Signature: "signature"},
		Enrollment:      &NodeEnrollmentAuthentication{IssuedAt: 123, MAC: "mac"},
	}
	payload, err := RegisterNodeSigningPayload(request, 123)
	if err != nil {
		t.Fatal(err)
	}
	expected := `{"nodeId":"node-a","displayName":"Node A","publicKey":"public-key","placement":{"kind":"local","requiresUserSession":false},"capabilities":{"operatingSystem":"linux","architecture":"x86_64","runtimeDrivers":["docker"],"resources":{"cpuTotalMillis":1000,"cpuAvailableMillis":500,"memoryTotalBytes":2048,"memoryAvailableBytes":1024,"diskTotalBytes":4096,"diskAvailableBytes":2048},"maxActiveRuntimes":1,"supportsPersistentVolumes":true,"supportsSnapshots":false,"supportsMigrationSource":false,"supportsMigrationTarget":false,"supportsDirectConnection":false,"supportsEncryptedRelay":false,"labels":{}},"protocolVersion":{"major":9,"minor":6,"patch":0},"enrollment":{"issuedAt":123,"mac":"mac"}}
praxis-node-proof-v1
123`
	if string(payload) != expected {
		t.Fatalf("payload mismatch\nwant: %s\n got: %s", expected, payload)
	}
}

func TestControlCommandPayloadBindsNodeSequenceLifetimeAndCommands(t *testing.T) {
	response := NodeHeartbeatResponse{
		AcknowledgedSequence: 7,
		AcknowledgedAt:       1001,
		Commands:             []NodeCommand{},
		Authentication: ControlCommandAuthentication{
			KeyID: "control-key-1", IssuedAt: 1000, ExpiresAt: 31000, Signature: "secret-signature",
		},
	}
	payload, err := NodeHeartbeatResponseSigningPayload("node-a", response)
	if err != nil {
		t.Fatalf("signing payload: %v", err)
	}
	want := "{\"keyId\":\"control-key-1\",\"issuedAt\":1000,\"expiresAt\":31000,\"nodeId\":\"node-a\",\"acknowledgedSequence\":7,\"acknowledgedAt\":1001,\"commands\":[]}\npraxis-control-node-command-v1"
	if string(payload) != want {
		t.Fatalf("payload = %q", payload)
	}
	if strings.Contains(response.Authentication.String(), "secret-signature") {
		t.Fatal("Control command signature leaked through String")
	}
}

func TestStrictDecodeRejectsUnknownPrincipalFields(t *testing.T) {
	body := []byte(`{"dpopAccessToken":"token","expiresAt":1700000000000,"tenantId":"tenant-a","userId":"user-a","runtimeId":"runtime-a","executionProfile":"standard","audience":"praxis-runtime","fencingRevision":"fencing-a","authorizationRevision":"revision-a","publicKeyThumbprint":"thumbprint-a","admin":true}`)
	var access RuntimePrincipalAccess
	if err := DecodeStrict(body, &access); err == nil {
		t.Fatal("unknown principal field accepted")
	}
}

func TestLaunchReceiptRejectsCredentialOrTenantFields(t *testing.T) {
	body := []byte(`{"runtimeId":"runtime-a","nodeId":"node-a","driver":"docker","imageDigest":"sha256:approved","securityProfileRevision":"runtime-security-v1","networkPolicyRevision":"runtime-network-v1","fencingToken":7,"workloadId":"workload-a","volumeId":"volume-a","networkId":"network-a","launchedAt":1700000000000,"tenantId":"tenant-a","token":"secret"}`)
	var receipt RuntimeLaunchReceipt
	if err := DecodeStrict(body, &receipt); err == nil {
		t.Fatal("Launch Receipt accepted caller-authored ownership or credential fields")
	}
}

func TestRuntimeInstanceIdentityRejectsCallerAuthoredOwnership(t *testing.T) {
	body := []byte(`{"runtimeId":"runtime-a","tenantId":"tenant-a"}`)
	var identity RuntimeInstanceIdentity
	if err := DecodeStrict(body, &identity); err == nil {
		t.Fatal("Runtime identity accepted caller-authored Tenant")
	}
}

func TestSensitiveValuesAreRedacted(t *testing.T) {
	principal := RuntimePrincipalAccess{DPoPAccessToken: "runtime-token", RuntimeID: "runtime-a"}
	bootstrap := RuntimeBootstrap{AccessSecret: "runtime-secret", Identity: RuntimeIdentityBootstrap{BootstrapSecret: "bootstrap-secret"}}
	for _, value := range []string{principal.String(), bootstrap.String()} {
		for _, forbidden := range []string{"runtime-token", "runtime-secret", "bootstrap-secret"} {
			if strings.Contains(value, forbidden) {
				t.Fatalf("sensitive value leaked by formatter: %s", value)
			}
		}
	}
}

func TestWorkspaceCommandHasTypedTaggedShape(t *testing.T) {
	command := NewEnsureRuntimeWorkspaceCommand(EnsureRuntimeWorkspaceCommand{
		CommandID: "command-a", WorkspaceID: "workspace-a", PolicyRevision: "revision-a",
		Policy: RuntimeWorkspacePolicy{
			Execution: NewRuntimeExternalAgentRoute(RuntimeCodingAgentRoute{Provider: "codex", Mode: CodingAgentApprove}),
		},
	})
	body, err := json.Marshal(command)
	if err != nil {
		t.Fatal(err)
	}
	var decoded RuntimeWorkspaceCommand
	if err := DecodeStrict(body, &decoded); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(body), "tenant") || strings.Contains(string(body), "secret") {
		t.Fatalf("workspace command contains forbidden ownership or credential data: %s", body)
	}
}
