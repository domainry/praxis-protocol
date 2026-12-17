package praxisprotocol

import (
	"fmt"
	"strconv"
)

type SafeCheckpoint struct {
	CheckpointID string     `json:"checkpointId"`
	CreatedAt    UnixMillis `json:"createdAt"`
}

type SnapshotStatus string

const (
	SnapshotCreating SnapshotStatus = "creating"
	SnapshotReady    SnapshotStatus = "ready"
	SnapshotFailed   SnapshotStatus = "failed"
	SnapshotDeleting SnapshotStatus = "deleting"
	SnapshotDeleted  SnapshotStatus = "deleted"
)

type Snapshot struct {
	SnapshotID       SnapshotID      `json:"snapshotId"`
	RuntimeOwnerKey  RuntimeOwnerKey `json:"runtimeOwnerKey"`
	RuntimeID        RuntimeID       `json:"runtimeId"`
	SourceNodeID     NodeID          `json:"sourceNodeId"`
	FencingToken     uint64          `json:"fencingToken"`
	Checkpoint       SafeCheckpoint  `json:"checkpoint"`
	Status           SnapshotStatus  `json:"status"`
	ArtifactUploadID *string         `json:"artifactUploadId"`
	ContentDigest    *string         `json:"contentDigest"`
	SizeBytes        *uint64         `json:"sizeBytes"`
	CreatedAt        UnixMillis      `json:"createdAt"`
}

type ArtifactUploadPurpose string

const ArtifactUploadRuntimeSnapshot ArtifactUploadPurpose = "runtime_snapshot"

type ArtifactUploadCapability struct {
	UploadID    string                `json:"uploadId"`
	BearerToken string                `json:"bearerToken"`
	Purpose     ArtifactUploadPurpose `json:"purpose"`
	RuntimeID   RuntimeID             `json:"runtimeId"`
	SnapshotID  SnapshotID            `json:"snapshotId"`
	NodeID      NodeID                `json:"nodeId"`
	MaxBytes    uint64                `json:"maxBytes"`
	ExpiresAt   UnixMillis            `json:"expiresAt"`
}

func (value ArtifactUploadCapability) String() string {
	return "ArtifactUploadCapability{upload_id:" + strconv.Quote(value.UploadID) + ", bearer_token:[redacted], purpose:" +
		strconv.Quote(string(value.Purpose)) + ", runtime_id:" + strconv.Quote(string(value.RuntimeID)) + ", snapshot_id:" +
		strconv.Quote(string(value.SnapshotID)) + ", node_id:" + strconv.Quote(string(value.NodeID)) + ", max_bytes:" +
		strconv.FormatUint(value.MaxBytes, 10) + ", expires_at:" + strconv.FormatInt(int64(value.ExpiresAt), 10) + "}"
}

func (value ArtifactUploadCapability) GoString() string { return value.String() }

func (value ArtifactUploadCapability) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type ArtifactUploadReceipt struct {
	UploadID      string     `json:"uploadId"`
	ContentDigest string     `json:"contentDigest"`
	SizeBytes     uint64     `json:"sizeBytes"`
	CompletedAt   UnixMillis `json:"completedAt"`
}

type ArtifactDownloadPurpose string

const ArtifactDownloadRuntimeSnapshot ArtifactDownloadPurpose = "runtime_snapshot"

type ArtifactDownloadCapability struct {
	DownloadID      string                  `json:"downloadId"`
	BearerToken     string                  `json:"bearerToken"`
	Purpose         ArtifactDownloadPurpose `json:"purpose"`
	RuntimeOwnerKey RuntimeOwnerKey         `json:"runtimeOwnerKey"`
	RuntimeID       RuntimeID               `json:"runtimeId"`
	SnapshotID      SnapshotID              `json:"snapshotId"`
	TargetNodeID    NodeID                  `json:"targetNodeId"`
	ContentDigest   string                  `json:"contentDigest"`
	SizeBytes       uint64                  `json:"sizeBytes"`
	ExpiresAt       UnixMillis              `json:"expiresAt"`
}

func (value ArtifactDownloadCapability) String() string {
	return "ArtifactDownloadCapability{download_id:" + strconv.Quote(value.DownloadID) + ", bearer_token:[redacted], purpose:" +
		strconv.Quote(string(value.Purpose)) + ", runtime_owner_key:" + strconv.Quote(string(value.RuntimeOwnerKey)) + ", runtime_id:" +
		strconv.Quote(string(value.RuntimeID)) + ", snapshot_id:" + strconv.Quote(string(value.SnapshotID)) + ", target_node_id:" +
		strconv.Quote(string(value.TargetNodeID)) + ", content_digest:" + strconv.Quote(value.ContentDigest) + ", size_bytes:" +
		strconv.FormatUint(value.SizeBytes, 10) + ", expires_at:" + strconv.FormatInt(int64(value.ExpiresAt), 10) + "}"
}

func (value ArtifactDownloadCapability) GoString() string { return value.String() }

func (value ArtifactDownloadCapability) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type SnapshotCommand struct {
	command string
	params  any
}

type CreateSnapshotCommand struct {
	CommandID   CommandID                `json:"commandId"`
	SnapshotID  SnapshotID               `json:"snapshotId"`
	Lease       RuntimeLease             `json:"lease"`
	Checkpoint  SafeCheckpoint           `json:"checkpoint"`
	Upload      ArtifactUploadCapability `json:"upload"`
	Traceparent string                   `json:"traceparent,omitempty"`
}

type DeleteSnapshotCommand struct {
	CommandID   CommandID  `json:"commandId"`
	SnapshotID  SnapshotID `json:"snapshotId"`
	Traceparent string     `json:"traceparent,omitempty"`
}

type InspectSnapshotCommand struct {
	CommandID   CommandID  `json:"commandId"`
	SnapshotID  SnapshotID `json:"snapshotId"`
	Traceparent string     `json:"traceparent,omitempty"`
}

func NewCreateSnapshotCommand(value CreateSnapshotCommand) SnapshotCommand {
	return SnapshotCommand{command: "create", params: value}
}

func (value SnapshotCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *SnapshotCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return ErrInvalidWireValue
	}
	switch command {
	case "create":
		var create CreateSnapshotCommand
		if err := DecodeStrict(raw, &create); err != nil {
			return err
		}
		value.command, value.params = command, create
	case "delete":
		var deleteCommand DeleteSnapshotCommand
		if err := DecodeStrict(raw, &deleteCommand); err != nil {
			return err
		}
		value.command, value.params = command, deleteCommand
	case "inspect":
		var inspect InspectSnapshotCommand
		if err := DecodeStrict(raw, &inspect); err != nil {
			return err
		}
		value.command, value.params = command, inspect
	default:
		return ErrInvalidWireValue
	}
	return nil
}

type CreateRuntimeSnapshotRequest struct {
	CommandID  CommandID  `json:"commandId"`
	RuntimeID  RuntimeID  `json:"runtimeId"`
	SnapshotID SnapshotID `json:"snapshotId"`
}

type SnapshotCommandAccepted struct {
	CommandID      CommandID      `json:"commandId"`
	RuntimeID      RuntimeID      `json:"runtimeId"`
	SnapshotID     SnapshotID     `json:"snapshotId"`
	ObservedStatus SnapshotStatus `json:"observedStatus"`
}

type MigrationCommand struct {
	command string
	params  any
}

type PrepareMigrationCommand struct {
	CommandID    CommandID      `json:"commandId"`
	MigrationID  MigrationID    `json:"migrationId"`
	SourceLease  RuntimeLease   `json:"sourceLease"`
	TargetNodeID NodeID         `json:"targetNodeId"`
	SnapshotID   SnapshotID     `json:"snapshotId"`
	Checkpoint   SafeCheckpoint `json:"checkpoint"`
}

type RestoreMigrationCommand struct {
	CommandID   CommandID                  `json:"commandId"`
	MigrationID MigrationID                `json:"migrationId"`
	SnapshotID  SnapshotID                 `json:"snapshotId"`
	TargetLease RuntimeLease               `json:"targetLease"`
	Download    ArtifactDownloadCapability `json:"download"`
}

type MigrationIdentityCommand struct {
	CommandID   CommandID   `json:"commandId"`
	MigrationID MigrationID `json:"migrationId"`
}

type AbortMigrationCommand struct {
	CommandID   CommandID   `json:"commandId"`
	MigrationID MigrationID `json:"migrationId"`
	Reason      string      `json:"reason"`
}

func NewPrepareMigrationCommand(value PrepareMigrationCommand) MigrationCommand {
	return MigrationCommand{command: "prepare", params: value}
}

func NewRestoreMigrationCommand(value RestoreMigrationCommand) MigrationCommand {
	return MigrationCommand{command: "restore", params: value}
}

func NewCommitMigrationCommand(value MigrationIdentityCommand) MigrationCommand {
	return MigrationCommand{command: "commit", params: value}
}

func NewAbortMigrationCommand(value AbortMigrationCommand) MigrationCommand {
	return MigrationCommand{command: "abort", params: value}
}

func (value MigrationCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *MigrationCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return ErrInvalidWireValue
	}
	switch command {
	case "prepare":
		var params PrepareMigrationCommand
		if DecodeStrict(raw, &params) != nil {
			return ErrInvalidWireValue
		}
		value.command, value.params = command, params
	case "restore":
		var params RestoreMigrationCommand
		if DecodeStrict(raw, &params) != nil {
			return ErrInvalidWireValue
		}
		value.command, value.params = command, params
	case "commit":
		var params MigrationIdentityCommand
		if DecodeStrict(raw, &params) != nil {
			return ErrInvalidWireValue
		}
		value.command, value.params = command, params
	case "abort":
		var params AbortMigrationCommand
		if DecodeStrict(raw, &params) != nil {
			return ErrInvalidWireValue
		}
		value.command, value.params = command, params
	default:
		return ErrInvalidWireValue
	}
	return nil
}
