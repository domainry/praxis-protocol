package praxisprotocol

import (
	"encoding/json"
	"strconv"
)

const (
	ControlCommandTrustBundleVersion = "praxis-control-command-trust-bundle-v1"
	ControlCommandIssuer             = "praxis-control"
	ControlCommandAudience           = "praxis-node"
	controlCommandSignatureDomain    = "praxis-control-node-command-v1"
)

type OperatingSystem string

const (
	OperatingSystemMacOS   OperatingSystem = "macos"
	OperatingSystemLinux   OperatingSystem = "linux"
	OperatingSystemWindows OperatingSystem = "windows"
)

type CPUArchitecture string

const (
	CPUArchitectureAArch64 CPUArchitecture = "aarch64"
	CPUArchitectureX8664   CPUArchitecture = "x86_64"
)

type NodeStatus string

const (
	NodeOnline   NodeStatus = "online"
	NodeBusy     NodeStatus = "busy"
	NodeSleeping NodeStatus = "sleeping"
	NodeOffline  NodeStatus = "offline"
)

type NodePlacement struct {
	Kind                string  `json:"kind"`
	RequiresUserSession *bool   `json:"requiresUserSession,omitempty"`
	Provider            string  `json:"provider,omitempty"`
	Region              string  `json:"region,omitempty"`
	AvailabilityZone    *string `json:"availabilityZone,omitempty"`
	SiteID              string  `json:"siteId,omitempty"`
	NetworkZone         string  `json:"networkZone,omitempty"`
	AirGapped           *bool   `json:"airGapped,omitempty"`
}

type NodeResources struct {
	CPUTotalMillis       uint64 `json:"cpuTotalMillis"`
	CPUAvailableMillis   uint64 `json:"cpuAvailableMillis"`
	MemoryTotalBytes     uint64 `json:"memoryTotalBytes"`
	MemoryAvailableBytes uint64 `json:"memoryAvailableBytes"`
	DiskTotalBytes       uint64 `json:"diskTotalBytes"`
	DiskAvailableBytes   uint64 `json:"diskAvailableBytes"`
}

type NodeCapabilities struct {
	OperatingSystem           OperatingSystem     `json:"operatingSystem"`
	Architecture              CPUArchitecture     `json:"architecture"`
	RuntimeDrivers            []RuntimeDriverKind `json:"runtimeDrivers"`
	Resources                 NodeResources       `json:"resources"`
	MaxActiveRuntimes         uint32              `json:"maxActiveRuntimes"`
	SupportsPersistentVolumes bool                `json:"supportsPersistentVolumes"`
	SupportsSnapshots         bool                `json:"supportsSnapshots"`
	SupportsMigrationSource   bool                `json:"supportsMigrationSource"`
	SupportsMigrationTarget   bool                `json:"supportsMigrationTarget"`
	SupportsDirectConnection  bool                `json:"supportsDirectConnection"`
	SupportsEncryptedRelay    bool                `json:"supportsEncryptedRelay"`
	Labels                    map[string]string   `json:"labels"`
}

type NodeAuthentication struct {
	IssuedAt  UnixMillis `json:"issuedAt"`
	Signature string     `json:"signature"`
}

func (value NodeAuthentication) String() string {
	return "NodeAuthentication{issued_at:" + strconv.FormatInt(int64(value.IssuedAt), 10) + ", signature:[redacted]}"
}

func (value NodeAuthentication) GoString() string { return value.String() }

type NodeEnrollmentAuthentication struct {
	IssuedAt UnixMillis `json:"issuedAt"`
	MAC      string     `json:"mac"`
}

func (value NodeEnrollmentAuthentication) String() string {
	return "NodeEnrollmentAuthentication{issued_at:" + strconv.FormatInt(int64(value.IssuedAt), 10) + ", mac:[redacted]}"
}

func (value NodeEnrollmentAuthentication) GoString() string { return value.String() }

type ControlCommandAuthentication struct {
	KeyID     string     `json:"keyId"`
	IssuedAt  UnixMillis `json:"issuedAt"`
	ExpiresAt UnixMillis `json:"expiresAt"`
	Signature string     `json:"signature"`
}

func (value ControlCommandAuthentication) String() string {
	return "ControlCommandAuthentication{key_id:" + strconv.Quote(value.KeyID) + ", issued_at:" + strconv.FormatInt(int64(value.IssuedAt), 10) + ", expires_at:" + strconv.FormatInt(int64(value.ExpiresAt), 10) + ", signature:[redacted]}"
}

func (value ControlCommandAuthentication) GoString() string { return value.String() }

type ControlCommandTrustKey struct {
	KeyID     string `json:"keyId"`
	Algorithm string `json:"algorithm"`
	PublicKey string `json:"publicKey"`
}

type ControlCommandTrustBundle struct {
	ContractVersion string                   `json:"contractVersion"`
	Issuer          string                   `json:"issuer"`
	Audience        string                   `json:"audience"`
	Keys            []ControlCommandTrustKey `json:"keys"`
}

type RegisterNodeRequest struct {
	NodeID          NodeID                        `json:"nodeId"`
	DisplayName     string                        `json:"displayName"`
	PublicKey       string                        `json:"publicKey"`
	Placement       NodePlacement                 `json:"placement"`
	Capabilities    NodeCapabilities              `json:"capabilities"`
	ProtocolVersion ProtocolVersion               `json:"protocolVersion"`
	Authentication  *NodeAuthentication           `json:"authentication,omitempty"`
	Enrollment      *NodeEnrollmentAuthentication `json:"enrollment,omitempty"`
}

type RegisterNodeResponse struct {
	NodeID                   NodeID          `json:"nodeId"`
	HeartbeatIntervalSeconds uint32          `json:"heartbeatIntervalSeconds"`
	AcceptedProtocolVersion  ProtocolVersion `json:"acceptedProtocolVersion"`
	RegisteredAt             UnixMillis      `json:"registeredAt"`
}

type NodeHeartbeatRequest struct {
	NodeID            NodeID               `json:"nodeId"`
	Sequence          uint64               `json:"sequence"`
	Status            NodeStatus           `json:"status"`
	Capabilities      NodeCapabilities     `json:"capabilities"`
	ActiveLeases      []RuntimeLease       `json:"activeLeases"`
	ObservedRuntimes  []RuntimeObservation `json:"observedRuntimes"`
	ObservedSnapshots []Snapshot           `json:"observedSnapshots"`
	SentAt            UnixMillis           `json:"sentAt"`
	Authentication    *NodeAuthentication  `json:"authentication,omitempty"`
}

func RegisterNodeSigningPayload(request RegisterNodeRequest, issuedAt UnixMillis) ([]byte, error) {
	request.Authentication = nil
	payload, err := json.Marshal(request)
	if err != nil {
		return nil, err
	}
	return appendProof(payload, "praxis-node-proof-v1", issuedAt), nil
}

func RegisterNodeEnrollmentPayload(request RegisterNodeRequest, issuedAt UnixMillis) ([]byte, error) {
	request.Authentication = nil
	request.Enrollment = nil
	payload, err := json.Marshal(request)
	if err != nil {
		return nil, err
	}
	return appendProof(payload, "praxis-node-enrollment-v1", issuedAt), nil
}

func NodeHeartbeatSigningPayload(request NodeHeartbeatRequest, issuedAt UnixMillis) ([]byte, error) {
	request.Authentication = nil
	payload, err := json.Marshal(request)
	if err != nil {
		return nil, err
	}
	return appendProof(payload, "praxis-node-proof-v1", issuedAt), nil
}

func appendProof(payload []byte, domain string, issuedAt UnixMillis) []byte {
	payload = append(payload, '\n')
	payload = append(payload, domain...)
	payload = append(payload, '\n')
	return strconv.AppendInt(payload, int64(issuedAt), 10)
}

type NodeCommand struct {
	command string
	params  any
}

func NewRuntimeNodeCommand(value RuntimeLifecycleCommand) NodeCommand {
	return NodeCommand{command: "runtime", params: value}
}

func NewSnapshotNodeCommand(value SnapshotCommand) NodeCommand {
	return NodeCommand{command: "snapshot", params: value}
}

func NewMigrationNodeCommand(value MigrationCommand) NodeCommand {
	return NodeCommand{command: "migration", params: value}
}

func NewConnectRelayNodeCommand(value ConnectRelayCommand) NodeCommand {
	return NodeCommand{command: "connect_relay", params: value}
}

func NewDisconnectRelayNodeCommand(value DisconnectRelayCommand) NodeCommand {
	return NodeCommand{command: "disconnect_relay", params: value}
}

func (value NodeCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *NodeCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return ErrInvalidWireValue
	}
	switch command {
	case "runtime":
		var runtime RuntimeLifecycleCommand
		if err := DecodeStrict(raw, &runtime); err != nil {
			return err
		}
		value.command, value.params = command, runtime
	case "snapshot":
		var snapshot SnapshotCommand
		if err := DecodeStrict(raw, &snapshot); err != nil {
			return err
		}
		value.command, value.params = command, snapshot
	case "migration":
		var migration MigrationCommand
		if err := DecodeStrict(raw, &migration); err != nil {
			return err
		}
		value.command, value.params = command, migration
	case "connect_relay":
		var relay ConnectRelayCommand
		if err := DecodeStrict(raw, &relay); err != nil {
			return err
		}
		value.command, value.params = command, relay
	case "disconnect_relay":
		var relay DisconnectRelayCommand
		if err := DecodeStrict(raw, &relay); err != nil {
			return err
		}
		value.command, value.params = command, relay
	default:
		return ErrInvalidWireValue
	}
	return nil
}

type NodeHeartbeatResponse struct {
	AcknowledgedSequence uint64                       `json:"acknowledgedSequence"`
	AcknowledgedAt       UnixMillis                   `json:"acknowledgedAt"`
	Commands             []NodeCommand                `json:"commands"`
	Authentication       ControlCommandAuthentication `json:"authentication"`
}

func NodeHeartbeatResponseSigningPayload(nodeID NodeID, response NodeHeartbeatResponse) ([]byte, error) {
	payload, err := json.Marshal(struct {
		KeyID                string        `json:"keyId"`
		IssuedAt             UnixMillis    `json:"issuedAt"`
		ExpiresAt            UnixMillis    `json:"expiresAt"`
		NodeID               NodeID        `json:"nodeId"`
		AcknowledgedSequence uint64        `json:"acknowledgedSequence"`
		AcknowledgedAt       UnixMillis    `json:"acknowledgedAt"`
		Commands             []NodeCommand `json:"commands"`
	}{
		KeyID: response.Authentication.KeyID, IssuedAt: response.Authentication.IssuedAt,
		ExpiresAt: response.Authentication.ExpiresAt, NodeID: nodeID,
		AcknowledgedSequence: response.AcknowledgedSequence, AcknowledgedAt: response.AcknowledgedAt,
		Commands: response.Commands,
	})
	if err != nil {
		return nil, err
	}
	payload = append(payload, '\n')
	return append(payload, controlCommandSignatureDomain...), nil
}

type NodeSummary struct {
	NodeID       NodeID           `json:"nodeId"`
	DisplayName  string           `json:"displayName"`
	Placement    NodePlacement    `json:"placement"`
	Status       NodeStatus       `json:"status"`
	Capabilities NodeCapabilities `json:"capabilities"`
	LastSeenAt   UnixMillis       `json:"lastSeenAt"`
}

type NodeList struct {
	Items []NodeSummary `json:"items"`
}
