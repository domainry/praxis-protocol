package praxisprotocol

import (
	"encoding/json"
	"fmt"
	"strconv"
)

type WorkspaceEventKind string

const (
	WorkspaceEventWorkspaceStatusChanged WorkspaceEventKind = "workspace_status_changed"
	WorkspaceEventRuntimeStatusChanged   WorkspaceEventKind = "runtime_status_changed"
	WorkspaceEventRunCreated             WorkspaceEventKind = "run_created"
	WorkspaceEventRunStatusChanged       WorkspaceEventKind = "run_status_changed"
	WorkspaceEventAgentSessionUpdate     WorkspaceEventKind = "agent_session_update"
	WorkspaceEventApprovalRequested      WorkspaceEventKind = "approval_requested"
	WorkspaceEventApprovalResolved       WorkspaceEventKind = "approval_resolved"
)

type WorkspaceEvent struct {
	EventID     EventID            `json:"eventId"`
	WorkspaceID WorkspaceID        `json:"workspaceId"`
	Sequence    EventSequence      `json:"sequence"`
	SessionID   *SessionID         `json:"sessionId"`
	OccurredAt  UnixMillis         `json:"occurredAt"`
	Data        WorkspaceEventData `json:"data"`
}

type WorkspaceStatusChanged struct {
	Previous WorkspaceStatus `json:"previous"`
	Current  WorkspaceStatus `json:"current"`
	Reason   *string         `json:"reason"`
}

func (value WorkspaceStatusChanged) String() string {
	return "WorkspaceStatusChanged{previous:" + strconv.Quote(string(value.Previous)) + ", current:" + strconv.Quote(string(value.Current)) + ", reason:[redacted]}"
}

func (value WorkspaceStatusChanged) GoString() string { return value.String() }

func (value WorkspaceStatusChanged) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type RuntimeStatusChanged struct {
	RuntimeID RuntimeID     `json:"runtimeId"`
	Previous  RuntimeStatus `json:"previous"`
	Current   RuntimeStatus `json:"current"`
	Reason    *string       `json:"reason"`
}

func (value RuntimeStatusChanged) String() string {
	return "RuntimeStatusChanged{runtime_id:" + strconv.Quote(string(value.RuntimeID)) + ", previous:" + strconv.Quote(string(value.Previous)) + ", current:" + strconv.Quote(string(value.Current)) + ", reason:[redacted]}"
}

func (value RuntimeStatusChanged) GoString() string { return value.String() }

func (value RuntimeStatusChanged) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type RunStatusChanged struct {
	RunID    RunID     `json:"runId"`
	Previous RunStatus `json:"previous"`
	Current  RunStatus `json:"current"`
	Error    *RunError `json:"error"`
}

type AgentSessionUpdate struct {
	RunID  RunID        `json:"runId"`
	Update AgentPayload `json:"update"`
}

type WorkspaceEventData struct {
	kind    WorkspaceEventKind
	payload any
}

func (value WorkspaceEventData) Kind() WorkspaceEventKind { return value.kind }

func (value WorkspaceEventData) String() string {
	return "WorkspaceEventData{kind:" + strconv.Quote(string(value.kind)) + ", payload:[redacted]}"
}

func (value WorkspaceEventData) GoString() string { return value.String() }

func (value WorkspaceEventData) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

func (value WorkspaceEventData) RunCreated() (Run, bool) {
	result, ok := value.payload.(Run)
	return result, ok && value.kind == WorkspaceEventRunCreated
}

func (value WorkspaceEventData) RunStatusChanged() (RunStatusChanged, bool) {
	result, ok := value.payload.(RunStatusChanged)
	return result, ok && value.kind == WorkspaceEventRunStatusChanged
}

func (value WorkspaceEventData) MarshalJSON() ([]byte, error) {
	if value.kind == "" || value.payload == nil {
		return nil, ErrInvalidWireValue
	}
	return json.Marshal(struct {
		Event   WorkspaceEventKind `json:"event"`
		Payload any                `json:"payload"`
	}{Event: value.kind, Payload: value.payload})
}

func (value *WorkspaceEventData) UnmarshalJSON(data []byte) error {
	if value == nil {
		return ErrInvalidWireValue
	}
	var envelope struct {
		Event   WorkspaceEventKind `json:"event"`
		Payload json.RawMessage    `json:"payload"`
	}
	if DecodeStrict(data, &envelope) != nil || envelope.Event == "" || len(envelope.Payload) == 0 {
		return ErrInvalidWireValue
	}
	var payload any
	switch envelope.Event {
	case WorkspaceEventWorkspaceStatusChanged:
		payload = &WorkspaceStatusChanged{}
	case WorkspaceEventRuntimeStatusChanged:
		payload = &RuntimeStatusChanged{}
	case WorkspaceEventRunCreated:
		payload = &Run{}
	case WorkspaceEventRunStatusChanged:
		payload = &RunStatusChanged{}
	case WorkspaceEventAgentSessionUpdate:
		payload = &AgentSessionUpdate{}
	case WorkspaceEventApprovalRequested:
		payload = &ApprovalRequest{}
	case WorkspaceEventApprovalResolved:
		payload = &ApprovalResolution{}
	default:
		return ErrInvalidWireValue
	}
	if DecodeStrict(envelope.Payload, payload) != nil {
		return ErrInvalidWireValue
	}
	switch typed := payload.(type) {
	case *WorkspaceStatusChanged:
		value.payload = *typed
	case *RuntimeStatusChanged:
		value.payload = *typed
	case *Run:
		value.payload = *typed
	case *RunStatusChanged:
		value.payload = *typed
	case *AgentSessionUpdate:
		value.payload = *typed
	case *ApprovalRequest:
		value.payload = *typed
	case *ApprovalResolution:
		value.payload = *typed
	default:
		return ErrInvalidWireValue
	}
	value.kind = envelope.Event
	return nil
}

type WorkspaceEventBatch struct {
	WorkspaceID  WorkspaceID      `json:"workspaceId"`
	Events       []WorkspaceEvent `json:"events"`
	LastSequence EventSequence    `json:"lastSequence"`
	HasMore      bool             `json:"hasMore"`
}
