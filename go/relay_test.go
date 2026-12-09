package praxisprotocol

import (
	"encoding/json"
	"strings"
	"testing"
)

func TestRelayAccessDebugRedactsConnectionTicket(t *testing.T) {
	value := RelayNodeTunnelAccess{Endpoint: "wss://relay.example.test/tunnel", ConnectionTicket: "secret-ticket", ExpiresAt: 123}
	if strings.Contains(value.String(), "secret-ticket") || strings.Contains(value.GoString(), "secret-ticket") {
		t.Fatal("Relay access debug output exposed the Connection Ticket")
	}
}

func TestNodeCommandRoundTripsConnectRelay(t *testing.T) {
	command := NewConnectRelayNodeCommand(ConnectRelayCommand{
		CommandID: "command-a",
		Access: RelayNodeTunnelAccess{
			Endpoint:         "wss://relay.example.test/v1/nodes/node-a/runtimes/runtime-a/routes/route-a/tunnel",
			ConnectionTicket: "connection-ticket",
			ExpiresAt:        123,
			Scope: RelayRouteScope{
				TenantID: "tenant-a", UserID: "user-a", RuntimeID: "runtime-a", NodeID: "node-a",
				RouteID: "route-a", AuthorizationRevision: "revision-a",
			},
		},
	})
	wire, err := json.Marshal(command)
	if err != nil {
		t.Fatal(err)
	}
	var decoded NodeCommand
	if err := DecodeStrict(wire, &decoded); err != nil {
		t.Fatal(err)
	}
	roundTrip, err := json.Marshal(decoded)
	if err != nil {
		t.Fatal(err)
	}
	if string(roundTrip) != string(wire) {
		t.Fatalf("Relay command changed during round trip: %s", roundTrip)
	}
}

func TestNodeCommandRejectsUnknownRelayFields(t *testing.T) {
	wire := []byte(`{"command":"connect_relay","params":{"commandId":"command-a","access":{"endpoint":"wss://relay.example.test/tunnel","connectionTicket":"ticket","expiresAt":123,"scope":{"tenantId":"tenant-a","userId":"user-a","runtimeId":"runtime-a","nodeId":"node-a","routeId":"route-a","authorizationRevision":"revision-a"},"unexpected":true}}`)
	var command NodeCommand
	if err := DecodeStrict(wire, &command); err == nil {
		t.Fatal("Relay command accepted an unknown field")
	}
}
