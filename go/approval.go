package praxisprotocol

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
)

const toolRequestPayloadContext = "praxis-tool-request-payload-v1"
const toolRequestFactContext = "praxis-tool-request-fact-v1"
const maximumToolRequestTTLMillis UnixMillis = 2 * 60 * 1000

type ApprovalStatus string

const (
	ApprovalPending   ApprovalStatus = "pending"
	ApprovalApproved  ApprovalStatus = "approved"
	ApprovalDenied    ApprovalStatus = "denied"
	ApprovalExpired   ApprovalStatus = "expired"
	ApprovalCancelled ApprovalStatus = "cancelled"
)

type ApprovalDecision string

const (
	ApprovalApprove ApprovalDecision = "approve"
	ApprovalDeny    ApprovalDecision = "deny"
)

type ToolRequestOrigin string

const (
	ToolOriginExternalCodingAgent ToolRequestOrigin = "external_coding_agent"
	ToolOriginRuntimeTool         ToolRequestOrigin = "runtime_tool"
)

type ToolCapability string

const (
	ToolCapabilityWorkspaceRead       ToolCapability = "workspace_read"
	ToolCapabilityWorkspaceChange     ToolCapability = "workspace_change"
	ToolCapabilityProcessExecution    ToolCapability = "process_execution"
	ToolCapabilityNetworkAccess       ToolCapability = "network_access"
	ToolCapabilityIntegrationCall     ToolCapability = "integration_call"
	ToolCapabilityExternalAgentAction ToolCapability = "external_agent_action"
	ToolCapabilityUnknown             ToolCapability = "unknown"
)

type ToolRiskLevel string

const (
	ToolRiskLow      ToolRiskLevel = "low"
	ToolRiskMedium   ToolRiskLevel = "medium"
	ToolRiskHigh     ToolRiskLevel = "high"
	ToolRiskCritical ToolRiskLevel = "critical"
)

type ToolRequestFact struct {
	WorkspaceID   WorkspaceID       `json:"workspaceId"`
	SessionID     SessionID         `json:"sessionId"`
	RunID         RunID             `json:"runId"`
	Origin        ToolRequestOrigin `json:"origin"`
	Provider      string            `json:"provider"`
	Capability    ToolCapability    `json:"capability"`
	MinimumRisk   ToolRiskLevel     `json:"minimumRisk"`
	PayloadDigest string            `json:"payloadDigest"`
	RequestDigest string            `json:"requestDigest"`
	RequestedAt   UnixMillis        `json:"requestedAt"`
	ExpiresAt     UnixMillis        `json:"expiresAt"`
}

type toolRequestFactSigningPayload struct {
	WorkspaceID   WorkspaceID       `json:"workspaceId"`
	SessionID     SessionID         `json:"sessionId"`
	RunID         RunID             `json:"runId"`
	Origin        ToolRequestOrigin `json:"origin"`
	Provider      string            `json:"provider"`
	Capability    ToolCapability    `json:"capability"`
	MinimumRisk   ToolRiskLevel     `json:"minimumRisk"`
	PayloadDigest string            `json:"payloadDigest"`
	RequestedAt   UnixMillis        `json:"requestedAt"`
	ExpiresAt     UnixMillis        `json:"expiresAt"`
}

func ToolRequestPayloadDigest(payload []byte) string {
	digest := sha256.New()
	_, _ = digest.Write([]byte(toolRequestPayloadContext))
	_, _ = digest.Write([]byte{'\n'})
	_, _ = digest.Write(payload)
	return fmt.Sprintf("%x", digest.Sum(nil))
}

func ToolRequestFactSigningPayload(fact ToolRequestFact) ([]byte, error) {
	if !validToolRequestFactFields(fact) {
		return nil, ErrInvalidWireValue
	}
	payload, err := json.Marshal(toolRequestFactSigningPayload{
		WorkspaceID: fact.WorkspaceID, SessionID: fact.SessionID, RunID: fact.RunID,
		Origin: fact.Origin, Provider: fact.Provider, Capability: fact.Capability,
		MinimumRisk: fact.MinimumRisk, PayloadDigest: fact.PayloadDigest,
		RequestedAt: fact.RequestedAt, ExpiresAt: fact.ExpiresAt,
	})
	if err != nil {
		return nil, err
	}
	payload = append(payload, '\n')
	payload = append(payload, toolRequestFactContext...)
	return payload, nil
}

func ToolRequestFactDigest(fact ToolRequestFact) (string, error) {
	payload, err := ToolRequestFactSigningPayload(fact)
	if err != nil {
		return "", err
	}
	digest := sha256.Sum256(payload)
	return fmt.Sprintf("%x", digest[:]), nil
}

func ValidateToolRequestFact(fact ToolRequestFact) error {
	digest, err := ToolRequestFactDigest(fact)
	if err != nil || digest != fact.RequestDigest {
		return ErrInvalidWireValue
	}
	return nil
}

func validToolRequestFactFields(value ToolRequestFact) bool {
	return validToolRequestIdentifier(string(value.WorkspaceID)) &&
		validToolRequestIdentifier(string(value.SessionID)) &&
		validToolRequestIdentifier(string(value.RunID)) &&
		validToolRequestIdentifier(value.Provider) &&
		validToolRequestOrigin(value.Origin) && validToolCapability(value.Capability) &&
		validToolRiskLevel(value.MinimumRisk) && validToolRequestDigest(value.PayloadDigest) &&
		value.RequestedAt > 0 && value.ExpiresAt > value.RequestedAt &&
		value.ExpiresAt-value.RequestedAt <= maximumToolRequestTTLMillis
}

func validToolRequestOrigin(value ToolRequestOrigin) bool {
	return value == ToolOriginExternalCodingAgent || value == ToolOriginRuntimeTool
}

func validToolCapability(value ToolCapability) bool {
	switch value {
	case ToolCapabilityWorkspaceRead, ToolCapabilityWorkspaceChange, ToolCapabilityProcessExecution,
		ToolCapabilityNetworkAccess, ToolCapabilityIntegrationCall, ToolCapabilityExternalAgentAction,
		ToolCapabilityUnknown:
		return true
	default:
		return false
	}
}

func validToolRiskLevel(value ToolRiskLevel) bool {
	return value == ToolRiskLow || value == ToolRiskMedium || value == ToolRiskHigh || value == ToolRiskCritical
}

func validToolRequestIdentifier(value string) bool {
	if len(value) == 0 || len(value) > 191 || !toolRequestAlphaNumeric(value[0]) {
		return false
	}
	for index := 1; index < len(value); index++ {
		if !toolRequestAlphaNumeric(value[index]) && value[index] != '.' && value[index] != '_' && value[index] != ':' && value[index] != '-' {
			return false
		}
	}
	return true
}

func toolRequestAlphaNumeric(value byte) bool {
	return value >= '0' && value <= '9' || value >= 'A' && value <= 'Z' || value >= 'a' && value <= 'z'
}

func validToolRequestDigest(value string) bool {
	if len(value) != 64 {
		return false
	}
	for index := range value {
		if (value[index] < '0' || value[index] > '9') && (value[index] < 'a' || value[index] > 'f') {
			return false
		}
	}
	return true
}

type ApprovalRequest struct {
	ApprovalID  ApprovalID      `json:"approvalId"`
	ToolRequest ToolRequestFact `json:"toolRequest"`
	Version     uint64          `json:"version"`
}

type EnterprisePolicyAuthority struct {
	TenantID       string `json:"tenantId"`
	PolicyRevision string `json:"policyRevision"`
}

type TrustedDeviceAuthority struct {
	TenantID              string   `json:"tenantId"`
	UserID                string   `json:"userId"`
	DeviceID              DeviceID `json:"deviceId"`
	AuthorizationRevision string   `json:"authorizationRevision"`
	DeviceKeyFingerprint  string   `json:"deviceKeyFingerprint"`
	PolicyRevision        string   `json:"policyRevision"`
}

type ApprovalDecisionAuthority struct {
	kind             string
	enterprisePolicy *EnterprisePolicyAuthority
	trustedDevice    *TrustedDeviceAuthority
}

func NewEnterprisePolicyAuthority(value EnterprisePolicyAuthority) ApprovalDecisionAuthority {
	return ApprovalDecisionAuthority{kind: "enterprise_policy", enterprisePolicy: &value}
}

func NewTrustedDeviceAuthority(value TrustedDeviceAuthority) ApprovalDecisionAuthority {
	return ApprovalDecisionAuthority{kind: "trusted_device", trustedDevice: &value}
}

func (value ApprovalDecisionAuthority) EnterprisePolicy() (EnterprisePolicyAuthority, bool) {
	if value.kind != "enterprise_policy" || value.enterprisePolicy == nil {
		return EnterprisePolicyAuthority{}, false
	}
	return *value.enterprisePolicy, true
}

func (value ApprovalDecisionAuthority) TrustedDevice() (TrustedDeviceAuthority, bool) {
	if value.kind != "trusted_device" || value.trustedDevice == nil {
		return TrustedDeviceAuthority{}, false
	}
	return *value.trustedDevice, true
}

func (value ApprovalDecisionAuthority) MarshalJSON() ([]byte, error) {
	var authority any
	switch value.kind {
	case "enterprise_policy":
		if value.enterprisePolicy == nil || value.trustedDevice != nil {
			return nil, fmt.Errorf("invalid enterprise policy approval authority")
		}
		authority = value.enterprisePolicy
	case "trusted_device":
		if value.trustedDevice == nil || value.enterprisePolicy != nil {
			return nil, fmt.Errorf("invalid trusted device approval authority")
		}
		authority = value.trustedDevice
	default:
		return nil, fmt.Errorf("invalid approval authority kind")
	}
	return json.Marshal(struct {
		Kind      string `json:"kind"`
		Authority any    `json:"authority"`
	}{Kind: value.kind, Authority: authority})
}

func (value *ApprovalDecisionAuthority) UnmarshalJSON(data []byte) error {
	var envelope struct {
		Kind      string          `json:"kind"`
		Authority json.RawMessage `json:"authority"`
	}
	if err := DecodeStrict(data, &envelope); err != nil {
		return err
	}
	switch envelope.Kind {
	case "enterprise_policy":
		var authority EnterprisePolicyAuthority
		if err := DecodeStrict(envelope.Authority, &authority); err != nil {
			return err
		}
		*value = NewEnterprisePolicyAuthority(authority)
	case "trusted_device":
		var authority TrustedDeviceAuthority
		if err := DecodeStrict(envelope.Authority, &authority); err != nil {
			return err
		}
		*value = NewTrustedDeviceAuthority(authority)
	default:
		return fmt.Errorf("invalid approval authority kind")
	}
	return nil
}

type ResolveApprovalCommand struct {
	CommandID         CommandID                 `json:"commandId"`
	ApprovalID        ApprovalID                `json:"approvalId"`
	ExpectedVersion   uint64                    `json:"expectedVersion"`
	WorkspaceID       WorkspaceID               `json:"workspaceId"`
	RunID             RunID                     `json:"runId"`
	ToolRequestDigest string                    `json:"toolRequestDigest"`
	Authority         ApprovalDecisionAuthority `json:"authority"`
	Decision          ApprovalDecision          `json:"decision"`
	RespondedAt       UnixMillis                `json:"respondedAt"`
	ExpiresAt         UnixMillis                `json:"expiresAt"`
}

type ApprovalResolution struct {
	ApprovalID ApprovalID                 `json:"approvalId"`
	Status     ApprovalStatus             `json:"status"`
	Authority  *ApprovalDecisionAuthority `json:"authority,omitempty"`
	ResolvedAt UnixMillis                 `json:"resolvedAt"`
	Version    uint64                     `json:"version"`
}

type ApprovalConflict struct {
	ApprovalID     ApprovalID     `json:"approvalId"`
	CurrentStatus  ApprovalStatus `json:"currentStatus"`
	CurrentVersion uint64         `json:"currentVersion"`
}

type ResolveApprovalResult struct {
	outcome    string
	resolution *ApprovalResolution
	conflict   *ApprovalConflict
}

func NewAcceptedApproval(value ApprovalResolution) ResolveApprovalResult {
	return ResolveApprovalResult{outcome: "accepted", resolution: &value}
}

func NewAlreadyResolvedApproval(value ApprovalResolution) ResolveApprovalResult {
	return ResolveApprovalResult{outcome: "already_resolved", resolution: &value}
}

func NewExpiredApproval(value ApprovalResolution) ResolveApprovalResult {
	return ResolveApprovalResult{outcome: "expired", resolution: &value}
}

func NewApprovalConflict(value ApprovalConflict) ResolveApprovalResult {
	return ResolveApprovalResult{outcome: "conflict", conflict: &value}
}

func NewApprovalNotFound() ResolveApprovalResult {
	return ResolveApprovalResult{outcome: "not_found"}
}

func (value ResolveApprovalResult) Outcome() string { return value.outcome }

func (value ResolveApprovalResult) Resolution() (ApprovalResolution, bool) {
	if value.resolution == nil {
		return ApprovalResolution{}, false
	}
	return *value.resolution, true
}

func (value ResolveApprovalResult) Conflict() (ApprovalConflict, bool) {
	if value.conflict == nil {
		return ApprovalConflict{}, false
	}
	return *value.conflict, true
}

func (value ResolveApprovalResult) MarshalJSON() ([]byte, error) {
	var resolution any
	switch value.outcome {
	case "accepted", "already_resolved", "expired":
		if value.resolution == nil || value.conflict != nil {
			return nil, fmt.Errorf("invalid approval resolution result")
		}
		resolution = value.resolution
	case "conflict":
		if value.conflict == nil || value.resolution != nil {
			return nil, fmt.Errorf("invalid approval conflict result")
		}
		resolution = value.conflict
	case "not_found":
		if value.resolution != nil || value.conflict != nil {
			return nil, fmt.Errorf("invalid approval not found result")
		}
		return json.Marshal(struct {
			Outcome string `json:"outcome"`
		}{Outcome: value.outcome})
	default:
		return nil, fmt.Errorf("invalid approval result outcome")
	}
	return json.Marshal(struct {
		Outcome    string `json:"outcome"`
		Resolution any    `json:"resolution"`
	}{Outcome: value.outcome, Resolution: resolution})
}

func (value *ResolveApprovalResult) UnmarshalJSON(data []byte) error {
	var envelope struct {
		Outcome    string          `json:"outcome"`
		Resolution json.RawMessage `json:"resolution"`
	}
	if err := DecodeStrict(data, &envelope); err != nil {
		return err
	}
	switch envelope.Outcome {
	case "accepted", "already_resolved", "expired":
		var resolution ApprovalResolution
		if err := DecodeStrict(envelope.Resolution, &resolution); err != nil {
			return err
		}
		*value = ResolveApprovalResult{outcome: envelope.Outcome, resolution: &resolution}
	case "conflict":
		var conflict ApprovalConflict
		if err := DecodeStrict(envelope.Resolution, &conflict); err != nil {
			return err
		}
		*value = NewApprovalConflict(conflict)
	case "not_found":
		if len(envelope.Resolution) != 0 {
			return ErrInvalidWireValue
		}
		*value = NewApprovalNotFound()
	default:
		return fmt.Errorf("invalid approval result outcome")
	}
	return nil
}
