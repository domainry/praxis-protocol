package praxisprotocol

import (
	"encoding/json"
	"fmt"
)

const trustedApprovalContext = "praxis-trusted-approval-v2"
const maximumTrustedApprovalTTLMillis UnixMillis = 2 * 60 * 1000

type TrustedApprovalChallenge struct {
	ChallengeID       CommandID        `json:"challengeId"`
	ApprovalID        ApprovalID       `json:"approvalId"`
	ExpectedVersion   uint64           `json:"expectedVersion"`
	WorkspaceID       WorkspaceID      `json:"workspaceId"`
	RunID             RunID            `json:"runId"`
	ToolRequestDigest string           `json:"toolRequestDigest"`
	PolicyRevision    string           `json:"policyRevision"`
	Decision          ApprovalDecision `json:"decision"`
	IssuedAt          UnixMillis       `json:"issuedAt"`
	ExpiresAt         UnixMillis       `json:"expiresAt"`
}

type DeviceAuthentication struct {
	DeviceID       DeviceID `json:"deviceId"`
	KeyFingerprint string   `json:"keyFingerprint"`
	Signature      string   `json:"signature"`
}

func (value DeviceAuthentication) String() string {
	return fmt.Sprintf("DeviceAuthentication{device_id:%q, key_fingerprint:%q, signature:[redacted]}", value.DeviceID, value.KeyFingerprint)
}

func (value DeviceAuthentication) GoString() string { return value.String() }

type TrustedApprovalRequest struct {
	Challenge      TrustedApprovalChallenge `json:"challenge"`
	Authentication DeviceAuthentication     `json:"authentication"`
}

func (value TrustedApprovalRequest) String() string {
	return fmt.Sprintf("TrustedApprovalRequest{challenge:%+v, authentication:%s}", value.Challenge, value.Authentication.String())
}

func (value TrustedApprovalRequest) GoString() string { return value.String() }

type VerifiedTrustedApproval struct {
	Challenge             TrustedApprovalChallenge `json:"challenge"`
	TenantID              string                   `json:"tenantId"`
	UserID                string                   `json:"userId"`
	DeviceID              DeviceID                 `json:"deviceId"`
	AuthorizationRevision string                   `json:"authorizationRevision"`
	KeyFingerprint        string                   `json:"keyFingerprint"`
	VerifiedAt            UnixMillis               `json:"verifiedAt"`
}

func TrustedApprovalSigningPayload(challenge TrustedApprovalChallenge) ([]byte, error) {
	if !validTrustedApprovalChallenge(challenge) {
		return nil, ErrInvalidWireValue
	}
	payload, err := json.Marshal(challenge)
	if err != nil {
		return nil, err
	}
	payload = append(payload, '\n')
	payload = append(payload, trustedApprovalContext...)
	return payload, nil
}

func validTrustedApprovalChallenge(value TrustedApprovalChallenge) bool {
	return validTrustedApprovalIdentifier(string(value.ChallengeID)) &&
		validTrustedApprovalIdentifier(string(value.ApprovalID)) &&
		validTrustedApprovalIdentifier(string(value.WorkspaceID)) &&
		validTrustedApprovalIdentifier(string(value.RunID)) &&
		validTrustedApprovalIdentifier(value.PolicyRevision) &&
		validTrustedApprovalDigest(value.ToolRequestDigest) &&
		(value.Decision == ApprovalApprove || value.Decision == ApprovalDeny) &&
		value.IssuedAt > 0 && value.ExpiresAt > value.IssuedAt &&
		value.ExpiresAt-value.IssuedAt <= maximumTrustedApprovalTTLMillis
}

func validTrustedApprovalIdentifier(value string) bool {
	if len(value) == 0 || len(value) > 191 || !trustedApprovalAlphaNumeric(value[0]) {
		return false
	}
	for index := 1; index < len(value); index++ {
		if !trustedApprovalAlphaNumeric(value[index]) && value[index] != '.' && value[index] != '_' && value[index] != ':' && value[index] != '-' {
			return false
		}
	}
	return true
}

func trustedApprovalAlphaNumeric(value byte) bool {
	return value >= '0' && value <= '9' || value >= 'A' && value <= 'Z' || value >= 'a' && value <= 'z'
}

func validTrustedApprovalDigest(value string) bool {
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
