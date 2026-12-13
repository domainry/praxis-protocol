package praxisprotocol

import "fmt"

type RelayRouteScope struct {
	TenantID              string    `json:"tenantId"`
	UserID                string    `json:"userId"`
	RuntimeID             RuntimeID `json:"runtimeId"`
	NodeID                NodeID    `json:"nodeId"`
	RouteID               string    `json:"routeId"`
	AuthorizationRevision string    `json:"authorizationRevision"`
}

type RelayNodeTunnelAccess struct {
	Endpoint         string          `json:"endpoint"`
	ConnectionTicket string          `json:"connectionTicket"`
	ExpiresAt        UnixMillis      `json:"expiresAt"`
	Scope            RelayRouteScope `json:"scope"`
}

func (value RelayNodeTunnelAccess) String() string {
	return fmt.Sprintf("RelayNodeTunnelAccess{endpoint:%q, connection_ticket:[redacted], expires_at:%d, scope:%v}", value.Endpoint, value.ExpiresAt, value.Scope)
}

func (value RelayNodeTunnelAccess) GoString() string { return value.String() }

type RelayClientProxyAccess struct {
	Endpoint         string          `json:"endpoint"`
	ConnectionTicket string          `json:"connectionTicket"`
	FrameKey         string          `json:"frameKey"`
	ExpiresAt        UnixMillis      `json:"expiresAt"`
	Scope            RelayRouteScope `json:"scope"`
}

func (value RelayClientProxyAccess) String() string {
	return fmt.Sprintf("RelayClientProxyAccess{endpoint:%q, connection_ticket:[redacted], frame_key:[redacted], expires_at:%d, scope:%v}", value.Endpoint, value.ExpiresAt, value.Scope)
}

func (value RelayClientProxyAccess) GoString() string { return value.String() }

func (value RelayClientProxyAccess) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}

type ConnectRelayCommand struct {
	CommandID CommandID             `json:"commandId"`
	Access    RelayNodeTunnelAccess `json:"access"`
}

type DisconnectRelayCommand struct {
	CommandID CommandID       `json:"commandId"`
	Scope     RelayRouteScope `json:"scope"`
	Reason    string          `json:"reason"`
}

type WorkspaceConnection struct {
	WorkspaceID WorkspaceID             `json:"workspaceId"`
	RuntimeID   RuntimeID               `json:"runtimeId"`
	NodeID      NodeID                  `json:"nodeId"`
	Endpoint    string                  `json:"endpoint"`
	Access      WorkspaceAccess         `json:"access"`
	Relay       *RelayClientProxyAccess `json:"relay,omitempty"`
}

func (value WorkspaceConnection) String() string {
	return fmt.Sprintf("WorkspaceConnection{workspace_id:%q, runtime_id:%q, node_id:%q, endpoint:[redacted], access:%v, relay:[redacted]}", value.WorkspaceID, value.RuntimeID, value.NodeID, value.Access)
}

func (value WorkspaceConnection) GoString() string { return value.String() }

func (value WorkspaceConnection) Format(state fmt.State, _ rune) {
	_, _ = state.Write([]byte(value.String()))
}
