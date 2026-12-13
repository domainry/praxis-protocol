package praxisprotocol

import (
	"bytes"
	"encoding/json"
	"errors"
	"io"
)

var ErrInvalidWireValue = errors.New("praxis protocol wire value is invalid")

type WorkspaceID string
type RuntimeOwnerKey string
type NodeID string
type RuntimeID string
type SessionID string
type RunID string
type ApprovalID string
type SnapshotID string
type MigrationID string
type CommandID string
type LeaseID string
type DeviceID string
type RepositoryBindingID string
type EnvironmentID string
type EventID string
type EventSequence uint64
type MessageID string
type UsageObservationID string
type UsageObservationSequence uint64
type UnixMillis int64

type RejectionCode string

const (
	RejectionInvalidState   RejectionCode = "invalid_state"
	RejectionStaleLease     RejectionCode = "stale_lease"
	RejectionAlreadyHandled RejectionCode = "already_handled"
	RejectionNotFound       RejectionCode = "not_found"
	RejectionUnsupported    RejectionCode = "unsupported"
	RejectionConflict       RejectionCode = "conflict"
)

type CommandRejection struct {
	CommandID CommandID     `json:"commandId"`
	Code      RejectionCode `json:"code"`
	Message   string        `json:"message"`
}

type ProtocolVersion struct {
	Major uint16 `json:"major"`
	Minor uint16 `json:"minor"`
	Patch uint16 `json:"patch"`
}

func CurrentProtocolVersion() ProtocolVersion {
	return ProtocolVersion{Major: ProtocolMajor, Minor: ProtocolMinor, Patch: ProtocolPatch}
}

func DecodeStrict(data []byte, target any) error {
	if len(data) == 0 || target == nil {
		return ErrInvalidWireValue
	}
	decoder := json.NewDecoder(bytes.NewReader(data))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(target); err != nil {
		return err
	}
	if err := decoder.Decode(&struct{}{}); !errors.Is(err, io.EOF) {
		return ErrInvalidWireValue
	}
	return nil
}

func marshalTagged(command string, params any) ([]byte, error) {
	if command == "" || params == nil {
		return nil, ErrInvalidWireValue
	}
	return json.Marshal(struct {
		Command string `json:"command"`
		Params  any    `json:"params"`
	}{Command: command, Params: params})
}

func decodeTagged(data []byte) (string, json.RawMessage, error) {
	var envelope struct {
		Command string          `json:"command"`
		Params  json.RawMessage `json:"params"`
	}
	if err := DecodeStrict(data, &envelope); err != nil || envelope.Command == "" || len(envelope.Params) == 0 {
		return "", nil, ErrInvalidWireValue
	}
	return envelope.Command, envelope.Params, nil
}
