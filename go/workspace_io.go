package praxisprotocol

type WorkspaceActivity struct {
	ActiveRuns     uint32          `json:"activeRuns"`
	LastActivityAt UnixMillis      `json:"lastActivityAt"`
	SafeCheckpoint *SafeCheckpoint `json:"safeCheckpoint,omitempty"`
}

func (value *WorkspaceActivity) UnmarshalJSON(data []byte) error {
	var wire struct {
		ActiveRuns     *uint32         `json:"activeRuns"`
		LastActivityAt *UnixMillis     `json:"lastActivityAt"`
		SafeCheckpoint *SafeCheckpoint `json:"safeCheckpoint,omitempty"`
	}
	if value == nil || DecodeStrict(data, &wire) != nil || wire.ActiveRuns == nil || wire.LastActivityAt == nil || *wire.LastActivityAt <= 0 {
		return ErrInvalidWireValue
	}
	*value = WorkspaceActivity{
		ActiveRuns: *wire.ActiveRuns, LastActivityAt: *wire.LastActivityAt, SafeCheckpoint: wire.SafeCheckpoint,
	}
	return nil
}
