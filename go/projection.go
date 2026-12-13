package praxisprotocol

import (
	"encoding/json"
	"fmt"
	"strconv"
)

type RuntimeFactKind string

const (
	RuntimeFactWorkspaceStatusChanged RuntimeFactKind = "workspace_status_changed"
	RuntimeFactRuntimeStatusChanged   RuntimeFactKind = "runtime_status_changed"
	RuntimeFactRunCreated             RuntimeFactKind = "run_created"
	RuntimeFactRunStatusChanged       RuntimeFactKind = "run_status_changed"
	RuntimeFactApprovalRequested      RuntimeFactKind = "approval_requested"
	RuntimeFactApprovalResolved       RuntimeFactKind = "approval_resolved"
)

type RuntimeFact struct {
	SourceEventID  EventID         `json:"sourceEventId"`
	WorkspaceID    WorkspaceID     `json:"workspaceId"`
	SourceSequence EventSequence   `json:"sourceSequence"`
	SessionID      *SessionID      `json:"sessionId"`
	OccurredAt     UnixMillis      `json:"occurredAt"`
	Data           RuntimeFactData `json:"data"`
}

type WorkspaceStatusFact struct {
	Previous WorkspaceStatus `json:"previous"`
	Current  WorkspaceStatus `json:"current"`
}

type RuntimeStatusFact struct {
	RuntimeID RuntimeID     `json:"runtimeId"`
	Previous  RuntimeStatus `json:"previous"`
	Current   RuntimeStatus `json:"current"`
}

type RunCreatedFact struct {
	RunID  RunID     `json:"runId"`
	Status RunStatus `json:"status"`
}

type RunStatusFact struct {
	RunID    RunID     `json:"runId"`
	Previous RunStatus `json:"previous"`
	Current  RunStatus `json:"current"`
}

type ApprovalRequestedFact struct {
	ApprovalID ApprovalID     `json:"approvalId"`
	RunID      RunID          `json:"runId"`
	Status     ApprovalStatus `json:"status"`
}

type ApprovalResolvedFact struct {
	ApprovalID ApprovalID     `json:"approvalId"`
	Status     ApprovalStatus `json:"status"`
}

type RuntimeFactData struct {
	kind    RuntimeFactKind
	payload any
}

func NewWorkspaceStatusFactData(value WorkspaceStatusFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactWorkspaceStatusChanged, payload: value}
}

func NewRuntimeStatusFactData(value RuntimeStatusFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactRuntimeStatusChanged, payload: value}
}

func NewRunCreatedFactData(value RunCreatedFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactRunCreated, payload: value}
}

func NewRunStatusFactData(value RunStatusFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactRunStatusChanged, payload: value}
}

func NewApprovalRequestedFactData(value ApprovalRequestedFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactApprovalRequested, payload: value}
}

func NewApprovalResolvedFactData(value ApprovalResolvedFact) RuntimeFactData {
	return RuntimeFactData{kind: RuntimeFactApprovalResolved, payload: value}
}

func (value RuntimeFactData) Kind() RuntimeFactKind { return value.kind }

func (value RuntimeFactData) String() string {
	return "RuntimeFactData{kind:" + strconv.Quote(string(value.kind)) + ", payload:[redacted]}"
}

func (value RuntimeFactData) GoString() string { return value.String() }

func (value RuntimeFactData) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

func (value RuntimeFactData) WorkspaceStatusChanged() (WorkspaceStatusFact, bool) {
	result, ok := value.payload.(WorkspaceStatusFact)
	return result, ok && value.kind == RuntimeFactWorkspaceStatusChanged
}

func (value RuntimeFactData) RuntimeStatusChanged() (RuntimeStatusFact, bool) {
	result, ok := value.payload.(RuntimeStatusFact)
	return result, ok && value.kind == RuntimeFactRuntimeStatusChanged
}

func (value RuntimeFactData) RunCreated() (RunCreatedFact, bool) {
	result, ok := value.payload.(RunCreatedFact)
	return result, ok && value.kind == RuntimeFactRunCreated
}

func (value RuntimeFactData) RunStatusChanged() (RunStatusFact, bool) {
	result, ok := value.payload.(RunStatusFact)
	return result, ok && value.kind == RuntimeFactRunStatusChanged
}

func (value RuntimeFactData) ApprovalRequested() (ApprovalRequestedFact, bool) {
	result, ok := value.payload.(ApprovalRequestedFact)
	return result, ok && value.kind == RuntimeFactApprovalRequested
}

func (value RuntimeFactData) ApprovalResolved() (ApprovalResolvedFact, bool) {
	result, ok := value.payload.(ApprovalResolvedFact)
	return result, ok && value.kind == RuntimeFactApprovalResolved
}

func (value RuntimeFactData) MarshalJSON() ([]byte, error) {
	if value.kind == "" || value.payload == nil {
		return nil, ErrInvalidWireValue
	}
	return json.Marshal(struct {
		Fact    RuntimeFactKind `json:"fact"`
		Payload any             `json:"payload"`
	}{Fact: value.kind, Payload: value.payload})
}

func (value *RuntimeFactData) UnmarshalJSON(data []byte) error {
	if value == nil {
		return ErrInvalidWireValue
	}
	var envelope struct {
		Fact    RuntimeFactKind `json:"fact"`
		Payload json.RawMessage `json:"payload"`
	}
	if DecodeStrict(data, &envelope) != nil || envelope.Fact == "" || len(envelope.Payload) == 0 {
		return ErrInvalidWireValue
	}
	var payload any
	switch envelope.Fact {
	case RuntimeFactWorkspaceStatusChanged:
		payload = &WorkspaceStatusFact{}
	case RuntimeFactRuntimeStatusChanged:
		payload = &RuntimeStatusFact{}
	case RuntimeFactRunCreated:
		payload = &RunCreatedFact{}
	case RuntimeFactRunStatusChanged:
		payload = &RunStatusFact{}
	case RuntimeFactApprovalRequested:
		payload = &ApprovalRequestedFact{}
	case RuntimeFactApprovalResolved:
		payload = &ApprovalResolvedFact{}
	default:
		return ErrInvalidWireValue
	}
	if DecodeStrict(envelope.Payload, payload) != nil {
		return ErrInvalidWireValue
	}
	switch typed := payload.(type) {
	case *WorkspaceStatusFact:
		value.payload = *typed
	case *RuntimeStatusFact:
		value.payload = *typed
	case *RunCreatedFact:
		value.payload = *typed
	case *RunStatusFact:
		value.payload = *typed
	case *ApprovalRequestedFact:
		value.payload = *typed
	case *ApprovalResolvedFact:
		value.payload = *typed
	default:
		return ErrInvalidWireValue
	}
	value.kind = envelope.Fact
	return nil
}

type GetRuntimeFactsRequest struct {
	WorkspaceID   WorkspaceID    `json:"workspaceId"`
	AfterSequence *EventSequence `json:"afterSequence"`
	Limit         uint32         `json:"limit"`
}

type RuntimeFactBatch struct {
	WorkspaceID  WorkspaceID   `json:"workspaceId"`
	Facts        []RuntimeFact `json:"facts"`
	LastSequence EventSequence `json:"lastSequence"`
	HasMore      bool          `json:"hasMore"`
}

type ExternalAgentTokenUsage struct {
	Input      uint64 `json:"input"`
	Output     uint64 `json:"output"`
	CacheRead  uint64 `json:"cacheRead"`
	CacheWrite uint64 `json:"cacheWrite"`
}

type ExternalAgentUsageObservation struct {
	ObservationID  UsageObservationID       `json:"observationId"`
	WorkspaceID    WorkspaceID              `json:"workspaceId"`
	SourceSequence UsageObservationSequence `json:"sourceSequence"`
	SessionID      SessionID                `json:"sessionId"`
	RunID          RunID                    `json:"runId"`
	MessageID      MessageID                `json:"messageId"`
	AgentProvider  string                   `json:"agentProvider"`
	ProviderModel  string                   `json:"providerModel"`
	Tokens         ExternalAgentTokenUsage  `json:"tokens"`
	ObservedAt     UnixMillis               `json:"observedAt"`
}

func (value ExternalAgentUsageObservation) String() string {
	return "ExternalAgentUsageObservation{observation_id:" + strconv.Quote(string(value.ObservationID)) +
		", workspace_id:" + strconv.Quote(string(value.WorkspaceID)) +
		", source_sequence:" + strconv.FormatUint(uint64(value.SourceSequence), 10) +
		", session_id:[redacted], run_id:[redacted], message_id:[redacted], agent_provider:[redacted], provider_model:[redacted]}"
}

func (value ExternalAgentUsageObservation) GoString() string { return value.String() }

func (value ExternalAgentUsageObservation) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type GetExternalAgentUsageObservationsRequest struct {
	WorkspaceID   WorkspaceID               `json:"workspaceId"`
	AfterSequence *UsageObservationSequence `json:"afterSequence"`
	Limit         uint32                    `json:"limit"`
}

type ExternalAgentUsageObservationBatch struct {
	WorkspaceID  WorkspaceID                     `json:"workspaceId"`
	Observations []ExternalAgentUsageObservation `json:"observations"`
	LastSequence UsageObservationSequence        `json:"lastSequence"`
	HasMore      bool                            `json:"hasMore"`
}
