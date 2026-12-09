package praxisprotocol

import (
	"encoding/json"
	"testing"
)

func TestWorkspaceCommandRoundTripsWithoutIdentityFields(t *testing.T) {
	command := NewCreateWorkspaceCommand(CreateWorkspaceCommand{
		CommandID: "command-a", WorkspaceID: "workspace-a",
		Spec: WorkspaceSpec{
			DisplayName: "Repository", CodingAgentProvider: "codex-acp", CodingAgentMode: CodingAgentAuto,
			ExecutionProfile: "standard", WorkspaceDiskBytes: 1 << 30,
		},
	})
	encoded, err := json.Marshal(command)
	if err != nil {
		t.Fatal(err)
	}
	var decoded WorkspaceCommand
	if err := DecodeStrict(encoded, &decoded); err != nil {
		t.Fatal(err)
	}
	if decoded.Command() != "create" {
		t.Fatalf("command=%q", decoded.Command())
	}
	params, ok := decoded.Params().(CreateWorkspaceCommand)
	if !ok || params.WorkspaceID != "workspace-a" || params.Spec.ExecutionProfile != "standard" {
		t.Fatalf("params=%#v", decoded.Params())
	}
}

func TestWorkspaceCreateRejectsSelfReportedIdentityAndRepositorySource(t *testing.T) {
	for _, field := range []string{"tenantId", "userId", "runtimeOwnerKey", "activeRuntimeId", "repository", "cloneUrl", "credentialSecretId"} {
		input := []byte(`{"command":"create","params":{"commandId":"command-a","workspaceId":"workspace-a","spec":{"displayName":"Repository","codingAgentProvider":"codex-acp","codingAgentMode":"auto","requestedModelId":null,"executionProfile":"standard","workspaceDiskBytes":1073741824,"` + field + `":"attacker"},"preferredNodeId":null}}`)
		var decoded WorkspaceCommand
		if err := DecodeStrict(input, &decoded); err == nil {
			t.Fatalf("accepted self-reported %s", field)
		}
	}
}
