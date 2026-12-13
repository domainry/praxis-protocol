package praxisprotocol

import (
	"encoding/json"
	"fmt"
	"strconv"
)

type RunStatus string

const (
	RunQueued        RunStatus = "queued"
	RunRunning       RunStatus = "running"
	RunAwaitingInput RunStatus = "awaiting_input"
	RunCompleted     RunStatus = "completed"
	RunFailed        RunStatus = "failed"
	RunCancelled     RunStatus = "cancelled"
)

type RunError struct {
	Code      string `json:"code"`
	Message   string `json:"message"`
	Retryable bool   `json:"retryable"`
}

func (value RunError) String() string {
	return "RunError{code:" + strconv.Quote(value.Code) + ", message:[redacted], retryable:" + strconv.FormatBool(value.Retryable) + "}"
}

func (value RunError) GoString() string { return value.String() }

func (value RunError) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type Run struct {
	RunID       RunID       `json:"runId"`
	WorkspaceID WorkspaceID `json:"workspaceId"`
	SessionID   SessionID   `json:"sessionId"`
	Status      RunStatus   `json:"status"`
	StartedAt   *UnixMillis `json:"startedAt"`
	FinishedAt  *UnixMillis `json:"finishedAt"`
	Error       *RunError   `json:"error"`
}

type AgentPayload struct {
	MediaType string          `json:"mediaType"`
	Body      json.RawMessage `json:"body"`
}

func (value AgentPayload) String() string {
	return "AgentPayload{media_type:" + strconv.Quote(value.MediaType) + ", body:[redacted]}"
}

func (value AgentPayload) GoString() string { return value.String() }

func (value AgentPayload) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}
