package praxisprotocol

import (
	"encoding/json"
	"fmt"
)

type ConversationTextResource struct {
	URI      string  `json:"uri"`
	MimeType *string `json:"mimeType"`
	Text     string  `json:"text"`
}

type ConversationContentBlock struct {
	kind    string
	payload any
}

func NewConversationText(text string) ConversationContentBlock {
	return ConversationContentBlock{kind: "text", payload: conversationText{Type: "text", Text: text}}
}

func NewConversationImage(mimeType, data string) ConversationContentBlock {
	return ConversationContentBlock{kind: "image", payload: conversationImage{Type: "image", MimeType: mimeType, Data: data}}
}

func NewConversationResource(resource ConversationTextResource) ConversationContentBlock {
	return ConversationContentBlock{kind: "resource", payload: conversationResource{Type: "resource", Resource: resource}}
}

func NewConversationResourceLink(name, uri string) ConversationContentBlock {
	return ConversationContentBlock{kind: "resource_link", payload: conversationResourceLink{Type: "resource_link", Name: name, URI: uri}}
}

func (value ConversationContentBlock) MarshalJSON() ([]byte, error) {
	switch value.kind {
	case "text", "image", "resource", "resource_link":
		return json.Marshal(value.payload)
	default:
		return nil, ErrInvalidWireValue
	}
}

func (value *ConversationContentBlock) UnmarshalJSON(data []byte) error {
	if value == nil {
		return ErrInvalidWireValue
	}
	var header struct {
		Type string `json:"type"`
	}
	if err := json.Unmarshal(data, &header); err != nil {
		return ErrInvalidWireValue
	}
	switch header.Type {
	case "text":
		var decoded conversationText
		if err := DecodeStrict(data, &decoded); err != nil || decoded.Type != header.Type {
			return ErrInvalidWireValue
		}
		value.kind, value.payload = header.Type, decoded
	case "image":
		var decoded conversationImage
		if err := DecodeStrict(data, &decoded); err != nil || decoded.Type != header.Type {
			return ErrInvalidWireValue
		}
		value.kind, value.payload = header.Type, decoded
	case "resource":
		var decoded conversationResource
		if err := DecodeStrict(data, &decoded); err != nil || decoded.Type != header.Type {
			return ErrInvalidWireValue
		}
		value.kind, value.payload = header.Type, decoded
	case "resource_link":
		var decoded conversationResourceLink
		if err := DecodeStrict(data, &decoded); err != nil || decoded.Type != header.Type {
			return ErrInvalidWireValue
		}
		value.kind, value.payload = header.Type, decoded
	default:
		return ErrInvalidWireValue
	}
	return nil
}

type conversationText struct {
	Type string `json:"type"`
	Text string `json:"text"`
}

type conversationImage struct {
	Type     string `json:"type"`
	MimeType string `json:"mimeType"`
	Data     string `json:"data"`
}

type conversationResource struct {
	Type     string                   `json:"type"`
	Resource ConversationTextResource `json:"resource"`
}

type conversationResourceLink struct {
	Type string `json:"type"`
	Name string `json:"name"`
	URI  string `json:"uri"`
}

type ConversationRevision struct {
	WorkspaceID   WorkspaceID   `json:"workspaceId"`
	SessionID     SessionID     `json:"sessionId"`
	EventSequence EventSequence `json:"eventSequence"`
}

type SubmitConversationPromptRequest struct {
	MessageID         string                     `json:"messageId"`
	AdmissionArtifact *string                    `json:"admissionArtifact,omitempty"`
	Content           []ConversationContentBlock `json:"content"`
}

func (value SubmitConversationPromptRequest) String() string {
	return fmt.Sprintf("SubmitConversationPromptRequest{message_id:%q, admission_artifact:%s, content_blocks:%d}",
		value.MessageID, redactedOptional(value.AdmissionArtifact), len(value.Content))
}

func (value SubmitConversationPromptRequest) GoString() string { return value.String() }

type SteerConversationRunRequest struct {
	MessageID         string                     `json:"messageId"`
	AdmissionArtifact *string                    `json:"admissionArtifact,omitempty"`
	ExpectedRunID     RunID                      `json:"expectedRunId"`
	Content           []ConversationContentBlock `json:"content"`
}

func (value SteerConversationRunRequest) String() string {
	return fmt.Sprintf("SteerConversationRunRequest{message_id:%q, admission_artifact:%s, expected_run_id:%q, content_blocks:%d}",
		value.MessageID, redactedOptional(value.AdmissionArtifact), value.ExpectedRunID, len(value.Content))
}

func (value SteerConversationRunRequest) GoString() string { return value.String() }

type StopConversationRunRequest struct {
	CommandID CommandID `json:"commandId"`
	Reason    string    `json:"reason"`
}

type ConversationRunAccepted struct {
	WorkspaceID WorkspaceID `json:"workspaceId"`
	SessionID   SessionID   `json:"sessionId"`
	RunID       RunID       `json:"runId"`
	MessageID   string      `json:"messageId"`
}

type RuntimeErrorCode string

const (
	RuntimeErrorInvalidRequest               RuntimeErrorCode = "invalid_request"
	RuntimeErrorUnauthorized                 RuntimeErrorCode = "unauthorized"
	RuntimeErrorForbidden                    RuntimeErrorCode = "forbidden"
	RuntimeErrorNotFound                     RuntimeErrorCode = "not_found"
	RuntimeErrorConflict                     RuntimeErrorCode = "conflict"
	RuntimeErrorConversationRevisionConflict RuntimeErrorCode = "conversation_revision_conflict"
	RuntimeErrorPayloadTooLarge              RuntimeErrorCode = "payload_too_large"
	RuntimeErrorTimeout                      RuntimeErrorCode = "timeout"
	RuntimeErrorAdmissionUnavailable         RuntimeErrorCode = "admission_unavailable"
	RuntimeErrorUpstreamUnavailable          RuntimeErrorCode = "upstream_unavailable"
	RuntimeErrorInternal                     RuntimeErrorCode = "internal"
)

type RuntimeErrorResponse struct {
	Code      RuntimeErrorCode `json:"code"`
	Message   string           `json:"message"`
	Retryable bool             `json:"retryable"`
}

func redactedOptional(value *string) string {
	if value == nil {
		return "<none>"
	}
	return "[redacted]"
}
