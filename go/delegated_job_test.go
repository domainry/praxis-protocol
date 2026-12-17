package praxisprotocol

import (
	"context"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestDelegatedJobClientRoundTrip(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "Bearer tok-1" {
			w.WriteHeader(http.StatusUnauthorized)
			return
		}
		switch {
		case r.Method == http.MethodPost && r.URL.Path == "/api/code/v1/delegated-jobs":
			w.WriteHeader(http.StatusAccepted)
			_ = json.NewEncoder(w).Encode(DelegatedJobDTO{JobID: "djob-1", Status: "pending", ProjectID: "proj-a"})
		case r.Method == http.MethodGet && r.URL.Path == "/api/code/v1/delegated-jobs/djob-1":
			_ = json.NewEncoder(w).Encode(DelegatedJobDTO{JobID: "djob-1", Status: "completed"})
		case r.Method == http.MethodGet && r.URL.Path == "/api/code/v1/delegated-jobs/djob-1/events/0":
			_ = json.NewEncoder(w).Encode(DelegatedJobEventsResponse{JobID: "djob-1", Events: []DelegatedJobEventDTO{{Seq: 1, Kind: "created"}}})
		case r.Method == http.MethodPost && r.URL.Path == "/api/code/v1/delegated-jobs/djob-1/cancel":
			_ = json.NewEncoder(w).Encode(map[string]any{"cancelledJobIds": []string{"djob-1"}})
		case r.Method == http.MethodGet && r.URL.Path == "/api/code/v1/delegated-jobs/djob-1/artifacts/diff-1":
			_ = json.NewEncoder(w).Encode(DelegatedArtifactRefDTO{ArtifactID: "diff-1", Kind: "git_diff", Content: "diff --git"})
		default:
			w.WriteHeader(http.StatusNotFound)
		}
	}))
	defer srv.Close()

	cli := &DelegatedJobClient{BaseURL: srv.URL, BearerToken: "tok-1"}
	ctx := context.Background()

	j, err := cli.Create(ctx, CreateDelegatedJobRequest{ProjectID: "proj-a", TargetCLI: "codex", Prompt: "fix", IdempotencyKey: "k1"})
	if err != nil || j.JobID != "djob-1" {
		t.Fatalf("create failed: %+v %v", j, err)
	}
	got, err := cli.Get(ctx, "djob-1")
	if err != nil || got.Status != "completed" {
		t.Fatalf("get failed: %+v %v", got, err)
	}
	evs, err := cli.ListEventsAfter(ctx, "djob-1", 0)
	if err != nil || len(evs.Events) != 1 {
		t.Fatalf("events failed: %+v %v", evs, err)
	}
	art, err := cli.ReadArtifact(ctx, "djob-1", "diff-1")
	if err != nil || art.ArtifactID != "diff-1" {
		t.Fatalf("artifact failed: %+v %v", art, err)
	}
	cancelled, err := cli.Cancel(ctx, "djob-1", "stop")
	if err != nil || len(cancelled) != 1 || cancelled[0] != "djob-1" {
		t.Fatalf("cancel failed: %+v %v", cancelled, err)
	}
}
