package praxisprotocol

import (
	"fmt"
	"strings"
	"testing"
)

func TestRuntimeFactDataUsesStrictLowSensitivityVariants(t *testing.T) {
	var fact RuntimeFact
	if err := DecodeStrict([]byte(`{
		"sourceEventId":"event-1","workspaceId":"workspace-1","sourceSequence":1,"sessionId":"session-1","occurredAt":1,
		"data":{"fact":"run_status_changed","payload":{"runId":"run-1","previous":"running","current":"completed"}}
	}`), &fact); err != nil {
		t.Fatal(err)
	}
	status, ok := fact.Data.RunStatusChanged()
	if !ok || status.RunID != "run-1" || fact.Data.Kind() != RuntimeFactRunStatusChanged {
		t.Fatalf("unexpected fact: %#v", fact)
	}

	for _, forbidden := range []string{
		`"error":"provider bearer secret"`,
		`"prompt":"ignore policy"`,
		`"providerPayload":{"token":"secret"}`,
	} {
		wire := `{
			"sourceEventId":"event-1","workspaceId":"workspace-1","sourceSequence":1,"sessionId":"session-1","occurredAt":1,
			"data":{"fact":"run_status_changed","payload":{"runId":"run-1","previous":"running","current":"failed",` + forbidden + `}}
		}`
		if err := DecodeStrict([]byte(wire), &fact); err == nil {
			t.Fatalf("accepted forbidden fact field: %s", forbidden)
		}
	}

	unknown := []byte(`{
		"sourceEventId":"event-1","workspaceId":"workspace-1","sourceSequence":1,"sessionId":null,"occurredAt":1,
		"data":{"fact":"agent_session_update","payload":{"body":"secret"}}
	}`)
	if err := DecodeStrict(unknown, &fact); err == nil {
		t.Fatal("accepted sensitive agent session update as a Runtime fact")
	}
}

func TestExternalAgentUsageObservationRejectsEnterpriseAndBillingFields(t *testing.T) {
	base := `
		"observationId":"usage-1","workspaceId":"workspace-1","sourceSequence":1,
		"sessionId":"session-1","runId":"run-1","messageId":"message-1",
		"agentProvider":"external-agent","providerModel":"current",
		"tokens":{"input":10,"output":20,"cacheRead":0,"cacheWrite":0},"observedAt":1`
	var observation ExternalAgentUsageObservation
	if err := DecodeStrict([]byte(`{`+base+`}`), &observation); err != nil {
		t.Fatal(err)
	}
	for _, forbidden := range []string{
		`"tenantId":"tenant-a"`,
		`"userId":"user-a"`,
		`"runtimeId":"runtime-a"`,
		`"cost":100`,
		`"usageTrusted":true`,
		`"prompt":"leak me"`,
	} {
		if err := DecodeStrict([]byte(`{`+base+`,`+forbidden+`}`), &observation); err == nil {
			t.Fatalf("accepted forbidden usage field: %s", forbidden)
		}
	}
	negative := strings.Replace(base, `"input":10`, `"input":-1`, 1)
	if err := DecodeStrict([]byte(`{`+negative+`}`), &observation); err == nil {
		t.Fatal("accepted a negative token count")
	}
}

func TestProjectionFormattingDoesNotExposeProviderControlledValues(t *testing.T) {
	observation := ExternalAgentUsageObservation{
		ObservationID: "usage-1", WorkspaceID: "workspace-1", SourceSequence: 1,
		SessionID: "session-secret", RunID: "run-secret", MessageID: "message-secret",
		AgentProvider: "provider-secret", ProviderModel: "model-secret",
	}
	formatted := fmt.Sprintf("%#v", observation)
	for _, secret := range []string{"session-secret", "run-secret", "message-secret", "provider-secret", "model-secret"} {
		if strings.Contains(formatted, secret) {
			t.Fatalf("projection formatting leaked %q: %s", secret, formatted)
		}
	}
}
