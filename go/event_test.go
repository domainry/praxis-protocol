package praxisprotocol

import (
	"fmt"
	"strings"
	"testing"
)

func TestWorkspaceEventDataRejectsUnknownFieldsAndExposesTypedRunFacts(t *testing.T) {
	var event WorkspaceEvent
	if err := DecodeStrict([]byte(`{
		"eventId":"event-1","workspaceId":"workspace-1","sequence":1,"sessionId":"session-1","occurredAt":1,
		"data":{"event":"run_created","payload":{"runId":"run-1","workspaceId":"workspace-1","sessionId":"session-1","status":"queued","startedAt":null,"finishedAt":null,"error":null}}
	}`), &event); err != nil {
		t.Fatal(err)
	}
	run, ok := event.Data.RunCreated()
	if !ok || run.RunID != "run-1" || event.Data.Kind() != WorkspaceEventRunCreated {
		t.Fatalf("unexpected event: %#v", event)
	}
	if err := DecodeStrict([]byte(`{
		"eventId":"event-1","workspaceId":"workspace-1","sequence":1,"sessionId":"session-1","occurredAt":1,
		"data":{"event":"run_created","payload":{"runId":"run-1","workspaceId":"workspace-1","sessionId":"session-1","status":"queued","startedAt":null,"finishedAt":null,"error":null,"tenantId":"tenant-a"}}
	}`), &event); err == nil {
		t.Fatal("accepted an unknown tenant field")
	}
}

func TestWorkspaceEventFormattingRedactsAgentPayload(t *testing.T) {
	var event WorkspaceEvent
	if err := DecodeStrict([]byte(`{
		"eventId":"event-1","workspaceId":"workspace-1","sequence":1,"sessionId":"session-1","occurredAt":1,
		"data":{"event":"agent_session_update","payload":{"runId":"run-1","update":{"mediaType":"application/json","body":{"token":"model-token-must-not-leak"}}}}
	}`), &event); err != nil {
		t.Fatal(err)
	}
	if formatted := event.Data.String(); formatted == "" || strings.Contains(formatted, "model-token-must-not-leak") {
		t.Fatalf("event formatting leaked payload: %s", formatted)
	}
	update, ok := event.Data.payload.(AgentSessionUpdate)
	if !ok || strings.Contains(update.Update.String(), "model-token-must-not-leak") {
		t.Fatalf("agent payload formatting leaked content: %#v", update)
	}
	reason := "provider-token-must-not-leak"
	status := WorkspaceStatusChanged{Previous: WorkspacePending, Current: WorkspaceReady, Reason: &reason}
	if strings.Contains(fmt.Sprintf("%#v", status), reason) {
		t.Fatalf("workspace status formatting leaked reason: %#v", status)
	}
}
