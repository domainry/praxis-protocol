package praxisprotocol

import (
	"encoding/json"
	"testing"
)

func TestWorkspaceActivityRequiresAuthoritativeActivityTime(t *testing.T) {
	var activity WorkspaceActivity
	if err := DecodeStrict([]byte(`{"activeRuns":0,"lastActivityAt":1234}`), &activity); err != nil {
		t.Fatal(err)
	}
	if activity.LastActivityAt != 1234 || activity.ActiveRuns != 0 || activity.SafeCheckpoint != nil {
		t.Fatalf("unexpected activity: %+v", activity)
	}
	encoded, err := json.Marshal(activity)
	if err != nil {
		t.Fatal(err)
	}
	if string(encoded) != `{"activeRuns":0,"lastActivityAt":1234}` {
		t.Fatalf("unexpected activity JSON: %s", encoded)
	}
}

func TestWorkspaceActivityRejectsUnknownFields(t *testing.T) {
	var activity WorkspaceActivity
	if err := DecodeStrict([]byte(`{"activeRuns":0,"lastActivityAt":1234,"tenantId":"tenant-a"}`), &activity); err == nil {
		t.Fatal("Workspace Activity accepted an enterprise identity field")
	}
}

func TestWorkspaceActivityRejectsMissingActivityTime(t *testing.T) {
	var activity WorkspaceActivity
	if err := DecodeStrict([]byte(`{"activeRuns":0}`), &activity); err == nil {
		t.Fatal("Workspace Activity accepted a missing activity time")
	}
}
