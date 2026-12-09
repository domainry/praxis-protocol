package praxisprotocol

import (
	"encoding/json"
	"fmt"
)

type WorkspaceStatus string

const (
	WorkspacePending     WorkspaceStatus = "pending"
	WorkspaceStarting    WorkspaceStatus = "starting"
	WorkspaceReady       WorkspaceStatus = "ready"
	WorkspaceStopping    WorkspaceStatus = "stopping"
	WorkspaceStopped     WorkspaceStatus = "stopped"
	WorkspaceSleeping    WorkspaceStatus = "sleeping"
	WorkspaceUnavailable WorkspaceStatus = "unavailable"
	WorkspaceFailed      WorkspaceStatus = "failed"
	WorkspaceDeleting    WorkspaceStatus = "deleting"
)

type RepositorySource struct {
	CloneURL string  `json:"cloneUrl"`
	Revision *string `json:"revision"`
}

type WorkspaceSpec struct {
	DisplayName         string               `json:"displayName"`
	CodingAgentProvider string               `json:"codingAgentProvider"`
	CodingAgentMode     CodingAgentMode      `json:"codingAgentMode"`
	RequestedModelID    *string              `json:"requestedModelId"`
	ExecutionProfile    string               `json:"executionProfile"`
	WorkspaceDiskBytes  uint64               `json:"workspaceDiskBytes"`
	RepositoryBindingID *RepositoryBindingID `json:"repositoryBindingId,omitempty"`
	EnvironmentID       *EnvironmentID       `json:"environmentId,omitempty"`
	BudgetID            *string              `json:"budgetId,omitempty"`
	Repository          *RepositorySource    `json:"repository"`
}

type Workspace struct {
	WorkspaceID     WorkspaceID     `json:"workspaceId"`
	RuntimeOwnerKey RuntimeOwnerKey `json:"runtimeOwnerKey"`
	Spec            WorkspaceSpec   `json:"spec"`
	Status          WorkspaceStatus `json:"status"`
	AssignedNodeID  *NodeID         `json:"assignedNodeId"`
	ActiveRuntimeID *RuntimeID      `json:"activeRuntimeId"`
	CreatedAt       UnixMillis      `json:"createdAt"`
	UpdatedAt       UnixMillis      `json:"updatedAt"`
}

type CreateWorkspaceCommand struct {
	CommandID       CommandID     `json:"commandId"`
	WorkspaceID     WorkspaceID   `json:"workspaceId"`
	Spec            WorkspaceSpec `json:"spec"`
	PreferredNodeID *NodeID       `json:"preferredNodeId"`
}

type WorkspaceIdentityCommand struct {
	CommandID   CommandID   `json:"commandId"`
	WorkspaceID WorkspaceID `json:"workspaceId"`
}

type DeleteWorkspaceCommand struct {
	CommandID   CommandID   `json:"commandId"`
	WorkspaceID WorkspaceID `json:"workspaceId"`
	DeleteData  bool        `json:"deleteData"`
}

type GetWorkspaceRequest struct {
	WorkspaceID WorkspaceID `json:"workspaceId"`
}

type ListWorkspacesRequest struct {
	Cursor *string `json:"cursor"`
	Limit  uint32  `json:"limit"`
}

type WorkspaceCommand struct {
	command string
	params  any
}

func NewCreateWorkspaceCommand(value CreateWorkspaceCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "create", params: value}
}

func NewStartWorkspaceCommand(value WorkspaceIdentityCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "start", params: value}
}

func NewStopWorkspaceCommand(value WorkspaceIdentityCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "stop", params: value}
}

func NewSleepWorkspaceCommand(value WorkspaceIdentityCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "sleep", params: value}
}

func NewResumeWorkspaceCommand(value WorkspaceIdentityCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "resume", params: value}
}

func NewDeleteWorkspaceCommand(value DeleteWorkspaceCommand) WorkspaceCommand {
	return WorkspaceCommand{command: "delete", params: value}
}

func NewGetWorkspaceCommand(value GetWorkspaceRequest) WorkspaceCommand {
	return WorkspaceCommand{command: "get", params: value}
}

func NewListWorkspacesCommand(value ListWorkspacesRequest) WorkspaceCommand {
	return WorkspaceCommand{command: "list", params: value}
}

func (value WorkspaceCommand) Command() string { return value.command }

func (value WorkspaceCommand) Params() any { return value.params }

func (value WorkspaceCommand) MarshalJSON() ([]byte, error) {
	return marshalTagged(value.command, value.params)
}

func (value *WorkspaceCommand) UnmarshalJSON(data []byte) error {
	command, raw, err := decodeTagged(data)
	if err != nil {
		return err
	}
	var params any
	switch command {
	case "create":
		params = &CreateWorkspaceCommand{}
	case "start", "stop", "sleep", "resume":
		params = &WorkspaceIdentityCommand{}
	case "delete":
		params = &DeleteWorkspaceCommand{}
	case "get":
		params = &GetWorkspaceRequest{}
	case "list":
		params = &ListWorkspacesRequest{}
	default:
		return fmt.Errorf("unknown Workspace command %q", command)
	}
	if err := DecodeStrict(raw, params); err != nil {
		return err
	}
	value.command, value.params = command, dereferenceWorkspaceParams(params)
	return nil
}

func dereferenceWorkspaceParams(value any) any {
	switch value := value.(type) {
	case *CreateWorkspaceCommand:
		return *value
	case *WorkspaceIdentityCommand:
		return *value
	case *DeleteWorkspaceCommand:
		return *value
	case *GetWorkspaceRequest:
		return *value
	case *ListWorkspacesRequest:
		return *value
	default:
		return value
	}
}

type WorkspaceCommandAccepted struct {
	CommandID      CommandID       `json:"commandId"`
	WorkspaceID    WorkspaceID     `json:"workspaceId"`
	ObservedStatus WorkspaceStatus `json:"observedStatus"`
}

type WorkspaceList struct {
	Items      []Workspace `json:"items"`
	NextCursor *string     `json:"nextCursor"`
}

type WorkspaceCommandResult struct {
	result string
	data   any
}

func NewWorkspaceAcceptedResult(value WorkspaceCommandAccepted) WorkspaceCommandResult {
	return WorkspaceCommandResult{result: "accepted", data: value}
}

func NewWorkspaceResult(value Workspace) WorkspaceCommandResult {
	return WorkspaceCommandResult{result: "workspace", data: value}
}

func NewWorkspaceListResult(value WorkspaceList) WorkspaceCommandResult {
	return WorkspaceCommandResult{result: "workspace_list", data: value}
}

func NewWorkspaceRejectedResult(value CommandRejection) WorkspaceCommandResult {
	return WorkspaceCommandResult{result: "rejected", data: value}
}

func (value WorkspaceCommandResult) Result() string { return value.result }

func (value WorkspaceCommandResult) Data() any { return value.data }

func (value WorkspaceCommandResult) MarshalJSON() ([]byte, error) {
	if value.result == "" || value.data == nil {
		return nil, ErrInvalidWireValue
	}
	return json.Marshal(struct {
		Result string `json:"result"`
		Data   any    `json:"data"`
	}{Result: value.result, Data: value.data})
}

func (value *WorkspaceCommandResult) UnmarshalJSON(data []byte) error {
	var envelope struct {
		Result string          `json:"result"`
		Data   json.RawMessage `json:"data"`
	}
	if err := DecodeStrict(data, &envelope); err != nil || envelope.Result == "" || len(envelope.Data) == 0 {
		return ErrInvalidWireValue
	}
	var target any
	switch envelope.Result {
	case "accepted":
		target = &WorkspaceCommandAccepted{}
	case "workspace":
		target = &Workspace{}
	case "workspace_list":
		target = &WorkspaceList{}
	case "rejected":
		target = &CommandRejection{}
	default:
		return fmt.Errorf("unknown Workspace result %q", envelope.Result)
	}
	if err := DecodeStrict(envelope.Data, target); err != nil {
		return err
	}
	value.result, value.data = envelope.Result, dereferenceWorkspaceResult(target)
	return nil
}

func dereferenceWorkspaceResult(value any) any {
	switch value := value.(type) {
	case *WorkspaceCommandAccepted:
		return *value
	case *Workspace:
		return *value
	case *WorkspaceList:
		return *value
	case *CommandRejection:
		return *value
	default:
		return value
	}
}

type ControlConfiguration struct {
	ProtocolVersion ProtocolVersion  `json:"protocolVersion"`
	RuntimeImage    OCIImage         `json:"runtimeImage"`
	RuntimeProfiles []RuntimeProfile `json:"runtimeProfiles"`
}
