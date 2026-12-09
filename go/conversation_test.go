package praxisprotocol

import (
	"encoding/json"
	"strings"
	"testing"
)

func TestConversationContentBlockRejectsUnknownFields(t *testing.T) {
	var block ConversationContentBlock
	if err := DecodeStrict([]byte(`{"type":"text","text":"hello","tenantId":"tenant-a"}`), &block); err == nil {
		t.Fatal("content block accepted an enterprise identity field")
	}
	if err := DecodeStrict([]byte(`{"type":"unknown","text":"hello"}`), &block); err == nil {
		t.Fatal("content block accepted an unknown type")
	}
}

func TestConversationRequestsUseAdmissionArtifactAndRedactIt(t *testing.T) {
	artifact := "signed-admission-artifact"
	request := SubmitConversationPromptRequest{
		MessageID:         "message-a",
		AdmissionArtifact: &artifact,
		Content:           []ConversationContentBlock{NewConversationText("hello")},
	}
	body, err := json.Marshal(request)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(body), `"admissionArtifact":"signed-admission-artifact"`) || strings.Contains(string(body), "conversationContext") {
		t.Fatalf("unexpected prompt wire contract: %s", body)
	}
	if strings.Contains(request.String(), artifact) || !strings.Contains(request.String(), "[redacted]") {
		t.Fatalf("admission artifact leaked by formatter: %s", request.String())
	}
	var decoded SubmitConversationPromptRequest
	if err := DecodeStrict(body, &decoded); err != nil {
		t.Fatal(err)
	}
	if err := DecodeStrict([]byte(`{"messageId":"message-a","conversationContext":"legacy","content":[{"type":"text","text":"hello"}]}`), &decoded); err == nil {
		t.Fatal("legacy conversation context was accepted")
	}
}
