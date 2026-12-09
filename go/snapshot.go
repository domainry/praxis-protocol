package praxisprotocol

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
	SnapshotID      SnapshotID      `json:"snapshotId"`
	RuntimeOwnerKey RuntimeOwnerKey `json:"runtimeOwnerKey"`
	RuntimeID       RuntimeID       `json:"runtimeId"`
	SourceNodeID    NodeID          `json:"sourceNodeId"`
	Checkpoint      SafeCheckpoint  `json:"checkpoint"`
	Status          SnapshotStatus  `json:"status"`
	ContentDigest   *string         `json:"contentDigest"`
	SizeBytes       *uint64         `json:"sizeBytes"`
	CreatedAt       UnixMillis      `json:"createdAt"`
}
