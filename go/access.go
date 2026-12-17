package praxisprotocol

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/binary"
	"strconv"
	"strings"
)

const (
	runtimeAccessTokenVersion    = "v1"
	runtimeAccessTokenContext    = "praxis-runtime-access-v1"
	workspaceAccessTokenVersion  = "v2"
	workspaceAccessTokenContext  = "praxis-runtime-workspace-access-v2\x00"
	relayFrameKeyContext         = "praxis-relay-frame-key-v2\x00"
	relayFrameKeyVersion         = "rfk2"
	maximumAccessSecretBytes     = 4096
	maximumAccessTokenBytes      = 16 << 10
	maximumAccessIdentifierBytes = 256
)

type VerifiedWorkspaceAccess struct {
	WorkspaceID WorkspaceID
	Profile     WorkspaceAccessProfile
	ExpiresAt   UnixMillis
}

func IssueRuntimeAccess(secret []byte, expiresAt UnixMillis) (RuntimeAccess, error) {
	if len(secret) == 0 || len(secret) > maximumAccessSecretBytes || expiresAt <= 0 {
		return RuntimeAccess{}, ErrInvalidWireValue
	}
	expires := strconv.FormatInt(int64(expiresAt), 10)
	message := runtimeAccessTokenContext + ":" + runtimeAccessTokenVersion + ":" + expires
	signature := signAccess(secret, []byte(message))
	return RuntimeAccess{
		Token:     runtimeAccessTokenVersion + "." + expires + "." + signature,
		ExpiresAt: expiresAt,
	}, nil
}

func AttenuateWorkspaceAccess(parent RuntimeAccess, workspaceID WorkspaceID, profile WorkspaceAccessProfile) (WorkspaceAccess, error) {
	if validateParentAccess(parent) != nil || !validAccessIdentifier(string(workspaceID)) || profile != WorkspaceAccessClientV1 {
		return WorkspaceAccess{}, ErrInvalidWireValue
	}
	expires := strconv.FormatInt(int64(parent.ExpiresAt), 10)
	workspace := base64.RawURLEncoding.EncodeToString([]byte(workspaceID))
	message, err := workspaceAccessMessage(expires, string(workspaceID), string(profile))
	if err != nil {
		return WorkspaceAccess{}, err
	}
	signature := signAccess([]byte(parent.Token), message)
	return WorkspaceAccess{
		WorkspaceID: workspaceID,
		Profile:     profile,
		Token:       strings.Join([]string{workspaceAccessTokenVersion, expires, workspace, string(profile), signature}, "."),
		ExpiresAt:   parent.ExpiresAt,
	}, nil
}

func VerifyWorkspaceAccess(secret []byte, access WorkspaceAccess, now UnixMillis) (VerifiedWorkspaceAccess, error) {
	verified, err := VerifyWorkspaceAccessToken(secret, access.Token, now)
	if err != nil || verified.WorkspaceID != access.WorkspaceID || verified.Profile != access.Profile || verified.ExpiresAt != access.ExpiresAt {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	return verified, nil
}

func VerifyWorkspaceAccessToken(secret []byte, token string, now UnixMillis) (VerifiedWorkspaceAccess, error) {
	if len(secret) == 0 || len(secret) > maximumAccessSecretBytes || token == "" || len(token) > maximumAccessTokenBytes {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	parts := strings.Split(token, ".")
	if len(parts) != 5 || parts[0] != workspaceAccessTokenVersion {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	expiresAt, err := parseAccessMillis(parts[1])
	if err != nil || expiresAt <= now {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	workspaceBytes, err := decodeCanonicalAccess(parts[2])
	if err != nil || !validAccessIdentifier(string(workspaceBytes)) || parts[3] != string(WorkspaceAccessClientV1) {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	parent, err := IssueRuntimeAccess(secret, expiresAt)
	if err != nil {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	message, err := workspaceAccessMessage(parts[1], string(workspaceBytes), parts[3])
	if err != nil || verifyAccess([]byte(parent.Token), message, parts[4]) != nil {
		return VerifiedWorkspaceAccess{}, ErrInvalidWireValue
	}
	return VerifiedWorkspaceAccess{
		WorkspaceID: WorkspaceID(workspaceBytes),
		Profile:     WorkspaceAccessClientV1,
		ExpiresAt:   expiresAt,
	}, nil
}

func WorkspaceRequestAllowed(access VerifiedWorkspaceAccess, method, requestPath string) bool {
	if access.Profile != WorkspaceAccessClientV1 || method != "GET" && method != "POST" || requestPath == "" || len(requestPath) > 4096 ||
		strings.ContainsAny(requestPath, "%\\?#") || strings.Contains(requestPath, "//") || !strings.HasPrefix(requestPath, "/") {
		return false
	}
	segments := strings.Split(strings.TrimPrefix(requestPath, "/"), "/")
	if len(segments) < 5 || segments[0] != "praxis" || segments[1] != "v1" || segments[2] != "workspaces" ||
		segments[3] != string(access.WorkspaceID) {
		return false
	}
	for _, segment := range segments {
		if !validAccessIdentifier(segment) {
			return false
		}
	}
	route := segments[4:]
	switch {
	case len(route) == 1 && route[0] == "sessions":
		return method == "GET" || method == "POST"
	case len(route) == 2 && route[0] == "sessions":
		return method == "GET" && validAccessIdentifier(route[1])
	case len(route) == 3 && route[0] == "sessions" && route[2] == "revision":
		return method == "GET" && validAccessIdentifier(route[1])
	case len(route) == 2 && route[0] == "coding-agent" && route[1] == "models":
		return method == "GET"
	case len(route) == 3 && route[0] == "sessions" && (route[2] == "runs" || route[2] == "model"):
		return method == "POST" && validAccessIdentifier(route[1])
	case len(route) == 4 && route[0] == "sessions" && route[2] == "runs":
		return method == "GET" && validAccessIdentifier(route[1]) && validAccessIdentifier(route[3])
	case len(route) == 5 && route[0] == "sessions" && route[2] == "runs":
		if !validAccessIdentifier(route[1]) || !validAccessIdentifier(route[3]) {
			return false
		}
		return route[4] == "execution-evidence" && method == "GET" ||
			route[4] == "steer" && method == "POST" || route[4] == "stop" && method == "POST"
	case len(route) == 1 && (route[0] == "events" || route[0] == "files" || route[0] == "file" || route[0] == "diff" || route[0] == "git" || route[0] == "pull-request"):
		return method == "GET"
	case len(route) == 2 && route[0] == "events" && route[1] == "stream":
		return method == "GET"
	case len(route) == 2 && route[0] == "coding-agent" && route[1] == "authentication":
		return method == "GET" || method == "POST"
	case len(route) == 3 && route[0] == "coding-agent" && route[1] == "authentication" && route[2] == "callback":
		return method == "POST"
	default:
		return false
	}
}

func DeriveRelayFrameKey(parent RuntimeAccess, scope RelayRouteScope) (string, error) {
	if validateParentAccess(parent) != nil {
		return "", ErrInvalidWireValue
	}
	fields := []string{
		scope.TenantID, scope.UserID, string(scope.RuntimeID), string(scope.NodeID), scope.RouteID,
		scope.AuthorizationRevision, strconv.FormatInt(int64(parent.ExpiresAt), 10),
	}
	message := make([]byte, 0, 256)
	message = append(message, relayFrameKeyContext...)
	for _, field := range fields {
		if !validAccessIdentifier(field) {
			return "", ErrInvalidWireValue
		}
		message = appendAccessField(message, field)
	}
	signature := signAccess([]byte(parent.Token), message)
	return relayFrameKeyVersion + "." + fields[len(fields)-1] + "." + signature, nil
}

func validateParentAccess(parent RuntimeAccess) error {
	if parent.Token == "" || len(parent.Token) > maximumAccessTokenBytes || parent.ExpiresAt <= 0 {
		return ErrInvalidWireValue
	}
	parts := strings.Split(parent.Token, ".")
	if len(parts) != 3 || parts[0] != runtimeAccessTokenVersion {
		return ErrInvalidWireValue
	}
	expiresAt, err := parseAccessMillis(parts[1])
	if err != nil || expiresAt != parent.ExpiresAt {
		return ErrInvalidWireValue
	}
	signature, err := decodeCanonicalAccess(parts[2])
	if err != nil || len(signature) != sha256.Size {
		return ErrInvalidWireValue
	}
	return nil
}

func workspaceAccessMessage(expires, workspaceID, profile string) ([]byte, error) {
	message := make([]byte, 0, 128)
	message = append(message, workspaceAccessTokenContext...)
	for _, field := range []string{expires, workspaceID, profile} {
		if uint64(len(field)) > uint64(^uint32(0)) {
			return nil, ErrInvalidWireValue
		}
		message = appendAccessField(message, field)
	}
	return message, nil
}

func appendAccessField(message []byte, value string) []byte {
	var length [4]byte
	binary.BigEndian.PutUint32(length[:], uint32(len(value)))
	message = append(message, length[:]...)
	return append(message, value...)
}

func signAccess(key, message []byte) string {
	mac := hmac.New(sha256.New, key)
	_, _ = mac.Write(message)
	return base64.RawURLEncoding.EncodeToString(mac.Sum(nil))
}

func verifyAccess(key, message []byte, signature string) error {
	decoded, err := decodeCanonicalAccess(signature)
	if err != nil || len(decoded) != sha256.Size {
		return ErrInvalidWireValue
	}
	mac := hmac.New(sha256.New, key)
	_, _ = mac.Write(message)
	if !hmac.Equal(decoded, mac.Sum(nil)) {
		return ErrInvalidWireValue
	}
	return nil
}

func decodeCanonicalAccess(value string) ([]byte, error) {
	decoded, err := base64.RawURLEncoding.DecodeString(value)
	if err != nil || base64.RawURLEncoding.EncodeToString(decoded) != value {
		return nil, ErrInvalidWireValue
	}
	return decoded, nil
}

func parseAccessMillis(value string) (UnixMillis, error) {
	parsed, err := strconv.ParseInt(value, 10, 64)
	if err != nil || parsed <= 0 || strconv.FormatInt(parsed, 10) != value {
		return 0, ErrInvalidWireValue
	}
	return UnixMillis(parsed), nil
}

func validAccessIdentifier(value string) bool {
	if value == "" || len(value) > maximumAccessIdentifierBytes {
		return false
	}
	for index := 0; index < len(value); index++ {
		character := value[index]
		if character < 'a' || character > 'z' {
			if character < 'A' || character > 'Z' {
				if character < '0' || character > '9' {
					if character != '-' && character != '_' && character != '.' && character != ':' {
						return false
					}
				}
			}
		}
	}
	return true
}
