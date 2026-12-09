package praxisprotocol

import "testing"

func TestRuntimeRepositoryRouteRejectsUpstreamAndCredentialFields(t *testing.T) {
	base := `{"execution":{"kind":"external_agent","route":{"provider":"codex-acp","mode":"auto","model":null}},"repository":{"brokerOrigin":"https://git.example.test","repositoryBindingId":"repository-1","bindingRevision":"sha256:0123456789abcdef","checkoutRevision":"main","access":"read_write"},"workspaceDiskBytes":1073741824}`
	var policy RuntimeWorkspacePolicy
	if err := DecodeStrict([]byte(base), &policy); err != nil {
		t.Fatal(err)
	}
	for _, field := range []string{"cloneUrl", "upstreamUrl", "credentialSecretId", "providerToken"} {
		input := `{"execution":{"kind":"external_agent","route":{"provider":"codex-acp","mode":"auto","model":null}},"repository":{"brokerOrigin":"https://git.example.test","repositoryBindingId":"repository-1","bindingRevision":"sha256:0123456789abcdef","checkoutRevision":"main","access":"read_write","` + field + `":"forbidden"},"workspaceDiskBytes":1073741824}`
		if err := DecodeStrict([]byte(input), &policy); err == nil {
			t.Fatalf("accepted forbidden Runtime repository field %q", field)
		}
	}
}
