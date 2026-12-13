package managementhttp

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	protocol "github.com/domainry/praxis-protocol/go/v9"
)

func TestRegistryPublishesMatchedPathValues(t *testing.T) {
	policy := mutationPolicy()
	policy.ID = "test.item.revoke"
	policy.PathPattern = "/api/test-management/v1/items/{itemID}/revoke"
	policy.ExactPermission.Action = "revoke"
	registry, err := New(Config{Policies: []protocol.ManagementEndpointSecurityPolicy{policy}})
	if err != nil {
		t.Fatal(err)
	}
	if err := registry.Handle(policy.ID, http.HandlerFunc(func(response http.ResponseWriter, request *http.Request) {
		if request.PathValue("itemID") != "item-a" {
			http.Error(response, "missing path value", http.StatusInternalServerError)
			return
		}
		response.WriteHeader(http.StatusNoContent)
	})); err != nil {
		t.Fatal(err)
	}
	handler, err := registry.Handler()
	if err != nil {
		t.Fatal(err)
	}
	request := httptest.NewRequest(http.MethodPost, "/api/test-management/v1/items/item-a/revoke", strings.NewReader(`{"name":"safe"}`))
	request.Header.Set("Origin", "https://console.example.com")
	request.Header.Set("Authorization", "Bearer access-token")
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Idempotency-Key", "request-a")
	response := httptest.NewRecorder()
	handler.ServeHTTP(response, request)
	if response.Code != http.StatusNoContent {
		t.Fatalf("status=%d body=%s", response.Code, response.Body.String())
	}
}
