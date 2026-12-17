package praxisprotocol

import (
	"encoding/json"
	"fmt"
)

type RuntimeRepositoryAccess string

const (
	RuntimeRepositoryReadOnly  RuntimeRepositoryAccess = "read_only"
	RuntimeRepositoryReadWrite RuntimeRepositoryAccess = "read_write"
)

type RuntimeRepositoryRoute struct {
	BrokerOrigin        string                  `json:"brokerOrigin"`
	RepositoryBindingID RepositoryBindingID     `json:"repositoryBindingId"`
	BindingRevision     string                  `json:"bindingRevision"`
	CheckoutRevision    *string                 `json:"checkoutRevision"`
	Access              RuntimeRepositoryAccess `json:"access"`
}

type CodingAgentMode string

const (
	CodingAgentAuto         CodingAgentMode = "auto"
	CodingAgentApprove      CodingAgentMode = "approve"
	CodingAgentSmartApprove CodingAgentMode = "smart_approve"
)

type RuntimeCodingAgentRoute struct {
	Provider string          `json:"provider"`
	Mode     CodingAgentMode `json:"mode"`
	Model    *string         `json:"model"`
}

type RuntimeModelInvocationProtocol string

const (
	RuntimeModelOpenAIResponses       RuntimeModelInvocationProtocol = "open_ai_responses"
	RuntimeModelOpenAIChatCompletions RuntimeModelInvocationProtocol = "open_ai_chat_completions"
	RuntimeModelAnthropicMessages     RuntimeModelInvocationProtocol = "anthropic_messages"
)

type RuntimeModelCapability string

const (
	RuntimeModelToolCalling RuntimeModelCapability = "tool_calling"
	RuntimeModelVision      RuntimeModelCapability = "vision"
	RuntimeModelReasoning   RuntimeModelCapability = "reasoning"
)

type RuntimeNativeModelRoute struct {
	GatewayOrigin      string                         `json:"gatewayOrigin"`
	RouteKey           string                         `json:"routeKey"`
	RouteRevision      string                         `json:"routeRevision"`
	InvocationProtocol RuntimeModelInvocationProtocol `json:"invocationProtocol"`
	Capabilities       []RuntimeModelCapability       `json:"capabilities"`
	Mode               CodingAgentMode                `json:"mode"`
}

type RuntimeExecutionRoute struct {
	kind          string
	externalAgent *RuntimeCodingAgentRoute
	nativeModel   *RuntimeNativeModelRoute
}

func NewRuntimeExternalAgentRoute(route RuntimeCodingAgentRoute) RuntimeExecutionRoute {
	return RuntimeExecutionRoute{kind: "external_agent", externalAgent: &route}
}

func NewRuntimeNativeModelRoute(route RuntimeNativeModelRoute) RuntimeExecutionRoute {
	return RuntimeExecutionRoute{kind: "native_model", nativeModel: &route}
}

func (value RuntimeExecutionRoute) ExternalAgent() (RuntimeCodingAgentRoute, bool) {
	if value.kind != "external_agent" || value.externalAgent == nil {
		return RuntimeCodingAgentRoute{}, false
	}
	return *value.externalAgent, true
}

func (value RuntimeExecutionRoute) NativeModel() (RuntimeNativeModelRoute, bool) {
	if value.kind != "native_model" || value.nativeModel == nil {
		return RuntimeNativeModelRoute{}, false
	}
	return *value.nativeModel, true
}

func (value RuntimeExecutionRoute) MarshalJSON() ([]byte, error) {
	var route any
	switch value.kind {
	case "external_agent":
		if value.externalAgent == nil || value.nativeModel != nil {
			return nil, fmt.Errorf("invalid external Agent execution route")
		}
		route = value.externalAgent
	case "native_model":
		if value.nativeModel == nil || value.externalAgent != nil {
			return nil, fmt.Errorf("invalid native Model execution route")
		}
		route = value.nativeModel
	default:
		return nil, fmt.Errorf("invalid Runtime execution route kind")
	}
	return json.Marshal(struct {
		Kind  string `json:"kind"`
		Route any    `json:"route"`
	}{Kind: value.kind, Route: route})
}

func (value *RuntimeExecutionRoute) UnmarshalJSON(data []byte) error {
	var envelope struct {
		Kind  string          `json:"kind"`
		Route json.RawMessage `json:"route"`
	}
	if err := DecodeStrict(data, &envelope); err != nil {
		return err
	}
	switch envelope.Kind {
	case "external_agent":
		var route RuntimeCodingAgentRoute
		if err := DecodeStrict(envelope.Route, &route); err != nil {
			return err
		}
		*value = NewRuntimeExternalAgentRoute(route)
	case "native_model":
		var route RuntimeNativeModelRoute
		if err := DecodeStrict(envelope.Route, &route); err != nil {
			return err
		}
		*value = NewRuntimeNativeModelRoute(route)
	default:
		return fmt.Errorf("invalid Runtime execution route kind")
	}
	return nil
}

type RuntimeWorkspacePolicy struct {
	Execution          RuntimeExecutionRoute   `json:"execution"`
	Repository         *RuntimeRepositoryRoute `json:"repository"`
	WorkspaceDiskBytes uint64                  `json:"workspaceDiskBytes"`
}

type RuntimeIdentityBootstrap struct {
	IdentityEndpoint string     `json:"identityEndpoint"`
	BootstrapID      string     `json:"bootstrapId"`
	BootstrapSecret  string     `json:"bootstrapSecret"`
	Audience         string     `json:"audience"`
	ExecutionProfile string     `json:"executionProfile"`
	ExpiresAt        UnixMillis `json:"expiresAt"`
}

func (value RuntimeIdentityBootstrap) String() string {
	return fmt.Sprintf("RuntimeIdentityBootstrap{identity_endpoint:%q, bootstrap_id:%q, bootstrap_secret:[redacted], audience:%q, execution_profile:%q, expires_at:%d}",
		value.IdentityEndpoint, value.BootstrapID, value.Audience, value.ExecutionProfile, value.ExpiresAt)
}

func (value RuntimeIdentityBootstrap) GoString() string { return value.String() }

type RuntimeBootstrap struct {
	Version         uint16                   `json:"version"`
	AccessSecret    string                   `json:"accessSecret"`
	RuntimeID       RuntimeID                `json:"runtimeId"`
	RuntimeOwnerKey RuntimeOwnerKey          `json:"runtimeOwnerKey"`
	Identity        RuntimeIdentityBootstrap `json:"identity"`
}

func (value RuntimeBootstrap) String() string {
	return fmt.Sprintf("RuntimeBootstrap{version:%d, access_secret:[redacted], runtime_id:%q, runtime_owner_key:%q, identity:%s}",
		value.Version, value.RuntimeID, value.RuntimeOwnerKey, value.Identity.String())
}

func (value RuntimeBootstrap) GoString() string { return value.String() }

type RuntimeDriverKind string

const (
	RuntimeDriverDocker RuntimeDriverKind = "docker"
	RuntimeDriverPodman RuntimeDriverKind = "podman"
)

type OCIImage struct {
	Reference string `json:"reference"`
	Digest    string `json:"digest"`
}

type RuntimeResources struct {
	CPUMillis   uint32 `json:"cpuMillis"`
	MemoryBytes uint64 `json:"memoryBytes"`
	VolumeBytes uint64 `json:"volumeBytes"`
	PIDsLimit   uint32 `json:"pidsLimit"`
}

type RuntimeSpec struct {
	Driver                  RuntimeDriverKind `json:"driver"`
	Image                   OCIImage          `json:"image"`
	Resources               RuntimeResources  `json:"resources"`
	SecurityProfileRevision string            `json:"securityProfileRevision"`
	NetworkPolicyRevision   string            `json:"networkPolicyRevision"`
}

type RuntimeProfile struct {
	ExecutionProfile   string           `json:"executionProfile"`
	Resources          RuntimeResources `json:"resources"`
	IdleTimeoutSeconds *uint32          `json:"idleTimeoutSeconds"`
}

type RuntimeLease struct {
	LeaseID         LeaseID         `json:"leaseId"`
	RuntimeOwnerKey RuntimeOwnerKey `json:"runtimeOwnerKey"`
	RuntimeID       RuntimeID       `json:"runtimeId"`
	NodeID          NodeID          `json:"nodeId"`
	FencingToken    uint64          `json:"fencingToken"`
	IssuedAt        UnixMillis      `json:"issuedAt"`
	ExpiresAt       UnixMillis      `json:"expiresAt"`
}

type RuntimeStatus string

const (
	RuntimeRequested RuntimeStatus = "requested"
	RuntimeCreating  RuntimeStatus = "creating"
	RuntimeStarting  RuntimeStatus = "starting"
	RuntimeReady     RuntimeStatus = "ready"
	RuntimeStopping  RuntimeStatus = "stopping"
	RuntimeStopped   RuntimeStatus = "stopped"
	RuntimeFailed    RuntimeStatus = "failed"
	RuntimeDeleting  RuntimeStatus = "deleting"
)

type Runtime struct {
	RuntimeID       RuntimeID       `json:"runtimeId"`
	RuntimeOwnerKey RuntimeOwnerKey `json:"runtimeOwnerKey"`
	NodeID          NodeID          `json:"nodeId"`
	Spec            RuntimeSpec     `json:"spec"`
	Status          RuntimeStatus   `json:"status"`
	Lease           RuntimeLease    `json:"lease"`
	CreatedAt       UnixMillis      `json:"createdAt"`
	UpdatedAt       UnixMillis      `json:"updatedAt"`
}

type RuntimeInstanceIdentity struct {
	RuntimeID RuntimeID `json:"runtimeId"`
}

type RuntimeAccess struct {
	Token     string     `json:"token"`
	ExpiresAt UnixMillis `json:"expiresAt"`
}

func (value RuntimeAccess) String() string {
	return fmt.Sprintf("RuntimeAccess{token:[redacted], expires_at:%d}", value.ExpiresAt)
}

func (value RuntimeAccess) GoString() string { return value.String() }

func (value RuntimeAccess) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type WorkspaceAccessProfile string

const WorkspaceAccessClientV1 WorkspaceAccessProfile = "workspace_client_v1"

type WorkspaceAccess struct {
	WorkspaceID WorkspaceID            `json:"workspaceId"`
	Profile     WorkspaceAccessProfile `json:"profile"`
	Token       string                 `json:"token"`
	ExpiresAt   UnixMillis             `json:"expiresAt"`
}

func (value WorkspaceAccess) String() string {
	return fmt.Sprintf("WorkspaceAccess{workspace_id:%q, profile:%q, token:[redacted], expires_at:%d}", value.WorkspaceID, value.Profile, value.ExpiresAt)
}

func (value WorkspaceAccess) GoString() string { return value.String() }

func (value WorkspaceAccess) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type RuntimePrincipalAccess struct {
	DPoPAccessToken       string     `json:"dpopAccessToken"`
	ExpiresAt             UnixMillis `json:"expiresAt"`
	TenantID              string     `json:"tenantId"`
	UserID                string     `json:"userId"`
	RuntimeID             RuntimeID  `json:"runtimeId"`
	ExecutionProfile      string     `json:"executionProfile"`
	Audience              string     `json:"audience"`
	FencingRevision       string     `json:"fencingRevision"`
	AuthorizationRevision string     `json:"authorizationRevision"`
	PublicKeyThumbprint   string     `json:"publicKeyThumbprint"`
}

type RuntimeLaunchReceipt struct {
	RuntimeID               RuntimeID         `json:"runtimeId"`
	NodeID                  NodeID            `json:"nodeId"`
	Driver                  RuntimeDriverKind `json:"driver"`
	ImageDigest             string            `json:"imageDigest"`
	SecurityProfileRevision string            `json:"securityProfileRevision"`
	NetworkPolicyRevision   string            `json:"networkPolicyRevision"`
	FencingToken            uint64            `json:"fencingToken"`
	WorkloadID              string            `json:"workloadId"`
	VolumeID                string            `json:"volumeId"`
	NetworkID               string            `json:"networkId"`
	LaunchedAt              UnixMillis        `json:"launchedAt"`
}

func (value RuntimePrincipalAccess) String() string {
	return fmt.Sprintf("RuntimePrincipalAccess{dpop_access_token:[redacted], expires_at:%d, tenant_id:%q, user_id:%q, runtime_id:%q, execution_profile:%q, audience:%q, fencing_revision:%q, authorization_revision:%q, public_key_thumbprint:%q}",
		value.ExpiresAt, value.TenantID, value.UserID, value.RuntimeID, value.ExecutionProfile, value.Audience, value.FencingRevision, value.AuthorizationRevision, value.PublicKeyThumbprint)
}

func (value RuntimePrincipalAccess) GoString() string { return value.String() }

type RuntimeObservation struct {
	Runtime         Runtime                 `json:"runtime"`
	LaunchReceipt   *RuntimeLaunchReceipt   `json:"launchReceipt,omitempty"`
	Endpoint        *string                 `json:"endpoint"`
	ControlEndpoint *string                 `json:"controlEndpoint,omitempty"`
	Access          *RuntimeAccess          `json:"access"`
	ControlAccess   *RuntimeAccess          `json:"controlAccess,omitempty"`
	PrincipalAccess *RuntimePrincipalAccess `json:"principalAccess,omitempty"`
	ActiveRuns      *uint32                 `json:"activeRuns"`
	SafeCheckpoint  *SafeCheckpoint         `json:"safeCheckpoint,omitempty"`
}

type CreateRuntimeCommand struct {
	CommandID   CommandID    `json:"commandId"`
	Spec        RuntimeSpec  `json:"spec"`
	Lease       RuntimeLease `json:"lease"`
	Traceparent string       `json:"traceparent,omitempty"`
}

type StartRuntimeCommand struct {
	CommandID   CommandID                `json:"commandId"`
	Lease       RuntimeLease             `json:"lease"`
	Identity    RuntimeIdentityBootstrap `json:"identity"`
	Traceparent string                   `json:"traceparent,omitempty"`
}

type StopRuntimeCommand struct {
	CommandID   CommandID    `json:"commandId"`
	Lease       RuntimeLease `json:"lease"`
	Reason      string       `json:"reason"`
	Sleep       bool         `json:"sleep"`
	Traceparent string       `json:"traceparent,omitempty"`
}

type DeleteRuntimeCommand struct {
	CommandID   CommandID    `json:"commandId"`
	Lease       RuntimeLease `json:"lease"`
	Traceparent string       `json:"traceparent,omitempty"`
}

type InspectRuntimeCommand struct {
	CommandID   CommandID `json:"commandId"`
	RuntimeID   RuntimeID `json:"runtimeId"`
	Traceparent string    `json:"traceparent,omitempty"`
}

type RuntimeLifecycleCommand struct {
	command string
	params  any
}

func NewCreateRuntimeCommand(value CreateRuntimeCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "create", params: value}
}

func NewStartRuntimeCommand(value StartRuntimeCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "start", params: value}
}

type RenewRuntimeLeaseCommand struct {
	CommandID   CommandID    `json:"commandId"`
	Lease       RuntimeLease `json:"lease"`
	Traceparent string       `json:"traceparent,omitempty"`
}

func NewRenewRuntimeLeaseCommand(value RenewRuntimeLeaseCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "renew", params: value}
}

func NewStopRuntimeCommand(value StopRuntimeCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "stop", params: value}
}

func NewDeleteRuntimeCommand(value DeleteRuntimeCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "delete", params: value}
}

func NewInspectRuntimeCommand(value InspectRuntimeCommand) RuntimeLifecycleCommand {
	return RuntimeLifecycleCommand{command: "inspect", params: value}
}

func (value RuntimeLifecycleCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *RuntimeLifecycleCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return err
	}
	var params any
	switch command {
	case "create":
		params = &CreateRuntimeCommand{}
	case "start":
		params = &StartRuntimeCommand{}
	case "renew":
		params = &RenewRuntimeLeaseCommand{}
	case "stop":
		params = &StopRuntimeCommand{}
	case "delete":
		params = &DeleteRuntimeCommand{}
	case "inspect":
		params = &InspectRuntimeCommand{}
	default:
		return ErrInvalidWireValue
	}
	if err := DecodeStrict(raw, params); err != nil {
		return err
	}
	value.command, value.params = command, params
	return nil
}

type RuntimeWorkspaceStatus string

const (
	RuntimeWorkspacePending   RuntimeWorkspaceStatus = "pending"
	RuntimeWorkspacePreparing RuntimeWorkspaceStatus = "preparing"
	RuntimeWorkspaceReady     RuntimeWorkspaceStatus = "ready"
	RuntimeWorkspaceQuiesced  RuntimeWorkspaceStatus = "quiesced"
	RuntimeWorkspaceFailed    RuntimeWorkspaceStatus = "failed"
	RuntimeWorkspaceDeleting  RuntimeWorkspaceStatus = "deleting"
)

type RuntimeWorkspace struct {
	WorkspaceID    WorkspaceID            `json:"workspaceId"`
	PolicyRevision string                 `json:"policyRevision"`
	Status         RuntimeWorkspaceStatus `json:"status"`
	CreatedAt      UnixMillis             `json:"createdAt"`
	UpdatedAt      UnixMillis             `json:"updatedAt"`
}

type EnsureRuntimeWorkspaceCommand struct {
	CommandID      CommandID              `json:"commandId"`
	WorkspaceID    WorkspaceID            `json:"workspaceId"`
	PolicyRevision string                 `json:"policyRevision"`
	Policy         RuntimeWorkspacePolicy `json:"policy"`
}

type RuntimeWorkspaceIdentityCommand struct {
	CommandID   CommandID   `json:"commandId"`
	WorkspaceID WorkspaceID `json:"workspaceId"`
}

type DeleteRuntimeWorkspaceCommand struct {
	CommandID   CommandID   `json:"commandId"`
	WorkspaceID WorkspaceID `json:"workspaceId"`
	DeleteData  bool        `json:"deleteData"`
}

type RuntimeWorkspaceCommand struct {
	command string
	params  any
}

func NewEnsureRuntimeWorkspaceCommand(value EnsureRuntimeWorkspaceCommand) RuntimeWorkspaceCommand {
	return RuntimeWorkspaceCommand{command: "ensure", params: value}
}

func NewQuiesceRuntimeWorkspaceCommand(value RuntimeWorkspaceIdentityCommand) RuntimeWorkspaceCommand {
	return RuntimeWorkspaceCommand{command: "quiesce", params: value}
}

func NewResumeRuntimeWorkspaceCommand(value RuntimeWorkspaceIdentityCommand) RuntimeWorkspaceCommand {
	return RuntimeWorkspaceCommand{command: "resume", params: value}
}

func NewDeleteRuntimeWorkspaceCommand(value DeleteRuntimeWorkspaceCommand) RuntimeWorkspaceCommand {
	return RuntimeWorkspaceCommand{command: "delete", params: value}
}

func (value RuntimeWorkspaceCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *RuntimeWorkspaceCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return err
	}
	var params any
	switch command {
	case "ensure":
		params = &EnsureRuntimeWorkspaceCommand{}
	case "quiesce", "resume":
		params = &RuntimeWorkspaceIdentityCommand{}
	case "delete":
		params = &DeleteRuntimeWorkspaceCommand{}
	default:
		return ErrInvalidWireValue
	}
	if err := DecodeStrict(raw, params); err != nil {
		return err
	}
	value.command, value.params = command, params
	return nil
}

type RuntimeWorkspaceCommandResult struct {
	CommandID CommandID        `json:"commandId"`
	Workspace RuntimeWorkspace `json:"workspace"`
}
