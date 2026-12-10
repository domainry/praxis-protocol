package praxisprotocol

import "strings"

const ManagementEndpointSecurityContractVersion = "praxis-management-endpoint-security-v1"

type ManagementEndpointKind string

const (
	ManagementEndpointRead   ManagementEndpointKind = "read"
	ManagementEndpointWrite  ManagementEndpointKind = "write"
	ManagementEndpointAction ManagementEndpointKind = "action"
)

type ManagementHTTPMethod string

const (
	ManagementMethodGet    ManagementHTTPMethod = "GET"
	ManagementMethodPost   ManagementHTTPMethod = "POST"
	ManagementMethodPut    ManagementHTTPMethod = "PUT"
	ManagementMethodPatch  ManagementHTTPMethod = "PATCH"
	ManagementMethodDelete ManagementHTTPMethod = "DELETE"
)

type ManagementCredentialMode string

const (
	ManagementCredentialBearerOnly    ManagementCredentialMode = "bearer_only"
	ManagementCredentialCookieSession ManagementCredentialMode = "cookie_session"
)

type ManagementCORSMode string

const (
	ManagementCORSDisabled     ManagementCORSMode = "disabled"
	ManagementCORSExactOrigins ManagementCORSMode = "exact_origins"
)

type ManagementCSRFMode string

const (
	ManagementCSRFNotApplicableBearerOnly ManagementCSRFMode = "not_applicable_bearer_only"
	ManagementCSRFSessionBoundToken       ManagementCSRFMode = "session_bound_token"
)

type ManagementIdempotencyMode string

const (
	ManagementIdempotencyNotApplicable ManagementIdempotencyMode = "not_applicable"
	ManagementIdempotencyRequired      ManagementIdempotencyMode = "required"
)

type ManagementContentKind string

const (
	ManagementContentOpaqueID  ManagementContentKind = "opaque_id"
	ManagementContentEnum      ManagementContentKind = "enum"
	ManagementContentPlainText ManagementContentKind = "plain_text"
	ManagementContentURL       ManagementContentKind = "url"
	ManagementContentMarkdown  ManagementContentKind = "markdown"
	ManagementContentRichText  ManagementContentKind = "rich_text"
	ManagementContentCode      ManagementContentKind = "code"
	ManagementContentTemplate  ManagementContentKind = "template"
	ManagementContentQuery     ManagementContentKind = "query"
	ManagementContentSecret    ManagementContentKind = "secret"
)

type ManagementPermission struct {
	Resource string `json:"resource"`
	Action   string `json:"action"`
}

type ManagementAssurancePolicy struct {
	MinimumACR              string   `json:"minimumAcr"`
	RequiredAMR             []string `json:"requiredAmr"`
	ReauthorizationRequired bool     `json:"reauthorizationRequired"`
}

type ManagementCORSPolicy struct {
	Mode             ManagementCORSMode `json:"mode"`
	AllowCredentials bool               `json:"allowCredentials"`
	AllowedOrigins   []string           `json:"allowedOrigins"`
	RequireOrigin    bool               `json:"requireOrigin"`
}

type ManagementFieldPolicy struct {
	JSONPointer    string                `json:"jsonPointer"`
	Kind           ManagementContentKind `json:"kind"`
	Required       bool                  `json:"required"`
	MinimumBytes   uint64                `json:"minimumBytes"`
	MaximumBytes   uint64                `json:"maximumBytes"`
	AllowedValues  []string              `json:"allowedValues"`
	AllowedSchemes []string              `json:"allowedSchemes"`
	AllowedOrigins []string              `json:"allowedOrigins"`
}

type ManagementBodyPolicy struct {
	MaximumBytes uint64                  `json:"maximumBytes"`
	ContentType  *string                 `json:"contentType"`
	StrictJSON   bool                    `json:"strictJson"`
	DTOPolicyID  string                  `json:"dtoPolicyId"`
	Fields       []ManagementFieldPolicy `json:"fields"`
}

type ManagementRateLimitPolicy struct {
	MaximumRequests uint64 `json:"maximumRequests"`
	WindowSeconds   uint64 `json:"windowSeconds"`
}

type ManagementAuditPolicy struct {
	SuccessEvent   string `json:"successEvent"`
	RejectionEvent string `json:"rejectionEvent"`
}

type ManagementEndpointSecurityPolicy struct {
	ContractVersion         string                    `json:"contractVersion"`
	ID                      string                    `json:"id"`
	Kind                    ManagementEndpointKind    `json:"kind"`
	Method                  ManagementHTTPMethod      `json:"method"`
	PathPattern             string                    `json:"pathPattern"`
	Audience                string                    `json:"audience"`
	ExactPermission         ManagementPermission      `json:"exactPermission"`
	Assurance               ManagementAssurancePolicy `json:"assurance"`
	CredentialMode          ManagementCredentialMode  `json:"credentialMode"`
	CORS                    ManagementCORSPolicy      `json:"cors"`
	CSRF                    ManagementCSRFMode        `json:"csrf"`
	CSRFHeaderName          *string                   `json:"csrfHeaderName"`
	AllowedQueryParameters  []string                  `json:"allowedQueryParameters"`
	Body                    ManagementBodyPolicy      `json:"body"`
	Idempotency             ManagementIdempotencyMode `json:"idempotency"`
	ExpectedVersionRequired bool                      `json:"expectedVersionRequired"`
	RateLimit               ManagementRateLimitPolicy `json:"rateLimit"`
	Audit                   ManagementAuditPolicy     `json:"audit"`
}

type ManagementSecurityAPISchema struct {
	Policies []ManagementEndpointSecurityPolicy `json:"policies"`
}

func (schema ManagementSecurityAPISchema) Validate() error {
	if len(schema.Policies) == 0 {
		return managementPolicyError("management security policy registry is empty")
	}
	type routeKey struct {
		method ManagementHTTPMethod
		path   string
	}
	identifiers := make(map[string]struct{}, len(schema.Policies))
	routes := make(map[routeKey]struct{}, len(schema.Policies))
	for _, policy := range schema.Policies {
		if err := policy.Validate(); err != nil {
			return err
		}
		if _, duplicate := identifiers[policy.ID]; duplicate {
			return managementPolicyError("management endpoint policy identifier is duplicated")
		}
		identifiers[policy.ID] = struct{}{}
		key := routeKey{method: policy.Method, path: policy.PathPattern}
		if _, duplicate := routes[key]; duplicate {
			return managementPolicyError("management endpoint route policy is duplicated")
		}
		routes[key] = struct{}{}
	}
	return nil
}

func (policy ManagementEndpointSecurityPolicy) Validate() error {
	if policy.ContractVersion != ManagementEndpointSecurityContractVersion ||
		!validManagementIdentifier(policy.ID, 160) || !validManagementIdentifier(policy.Audience, 160) ||
		!validManagementIdentifier(policy.ExactPermission.Resource, 160) || !validManagementIdentifier(policy.ExactPermission.Action, 160) ||
		!validManagementIdentifier(policy.Audit.SuccessEvent, 160) || !validManagementIdentifier(policy.Audit.RejectionEvent, 160) ||
		!validManagementPath(policy.PathPattern) {
		return managementPolicyError("management endpoint identity is invalid")
	}
	if policy.RateLimit.MaximumRequests == 0 || policy.RateLimit.WindowSeconds == 0 || policy.RateLimit.WindowSeconds > 3600 {
		return managementPolicyError("management endpoint rate limit is invalid")
	}
	if policy.CORS.Mode != ManagementCORSDisabled && policy.CORS.Mode != ManagementCORSExactOrigins {
		return managementPolicyError("management CORS mode is invalid")
	}
	if policy.CORS.Mode == ManagementCORSDisabled && (len(policy.CORS.AllowedOrigins) != 0 || policy.CORS.RequireOrigin) ||
		policy.CORS.Mode == ManagementCORSExactOrigins && (len(policy.CORS.AllowedOrigins) == 0 || !uniqueManagementOrigins(policy.CORS.AllowedOrigins)) {
		return managementPolicyError("management CORS policy is invalid")
	}
	if policy.Method != ManagementMethodGet && policy.Method != ManagementMethodPost && policy.Method != ManagementMethodPut &&
		policy.Method != ManagementMethodPatch && policy.Method != ManagementMethodDelete {
		return managementPolicyError("management HTTP method is invalid")
	}
	if !validManagementIdentifier(policy.Assurance.MinimumACR, 200) || len(policy.Assurance.RequiredAMR) > 16 ||
		!uniqueManagementIdentifiers(policy.Assurance.RequiredAMR, 80) {
		return managementPolicyError("management endpoint assurance is invalid")
	}
	switch policy.CredentialMode {
	case ManagementCredentialBearerOnly:
		if policy.CSRF != ManagementCSRFNotApplicableBearerOnly || policy.CSRFHeaderName != nil || policy.CORS.AllowCredentials {
			return managementPolicyError("bearer management security policy is invalid")
		}
	case ManagementCredentialCookieSession:
		if policy.CSRF != ManagementCSRFSessionBoundToken || policy.CSRFHeaderName == nil || !validManagementHTTPHeaderName(*policy.CSRFHeaderName) ||
			!policy.CORS.AllowCredentials || policy.CORS.Mode != ManagementCORSExactOrigins || !policy.CORS.RequireOrigin {
			return managementPolicyError("cookie management security policy is invalid")
		}
	default:
		return managementPolicyError("management credential mode is invalid")
	}
	read := policy.Method == ManagementMethodGet
	if policy.Kind == ManagementEndpointRead && !read ||
		(policy.Kind == ManagementEndpointWrite || policy.Kind == ManagementEndpointAction) && read ||
		policy.Kind != ManagementEndpointRead && policy.Kind != ManagementEndpointWrite && policy.Kind != ManagementEndpointAction {
		return managementPolicyError("management endpoint kind and method disagree")
	}
	if read {
		if policy.Idempotency != ManagementIdempotencyNotApplicable || policy.ExpectedVersionRequired {
			return managementPolicyError("management read mutation policy is invalid")
		}
	} else if policy.Idempotency != ManagementIdempotencyRequired {
		return managementPolicyError("management mutation idempotency is required")
	}
	if len(policy.AllowedQueryParameters) > 64 || !uniqueManagementQueryParameters(policy.AllowedQueryParameters) ||
		!read && len(policy.AllowedQueryParameters) != 0 {
		return managementPolicyError("management endpoint query policy is invalid")
	}
	if !validManagementBody(policy.Body) {
		return managementPolicyError("management body content policy is invalid")
	}
	return nil
}

type managementPolicyValidationError string

func (value managementPolicyValidationError) Error() string { return string(value) }

func managementPolicyError(value string) error { return managementPolicyValidationError(value) }

func validManagementBody(body ManagementBodyPolicy) bool {
	if !validManagementIdentifier(body.DTOPolicyID, 160) || body.MaximumBytes > 16<<20 {
		return false
	}
	if body.ContentType == nil && body.MaximumBytes == 0 {
		return !body.StrictJSON && len(body.Fields) == 0
	}
	if body.ContentType == nil || *body.ContentType != "application/json" || body.MaximumBytes == 0 || !body.StrictJSON {
		return false
	}
	seen := make(map[string]struct{}, len(body.Fields))
	for _, field := range body.Fields {
		if _, duplicate := seen[field.JSONPointer]; duplicate || !validManagementField(field) {
			return false
		}
		seen[field.JSONPointer] = struct{}{}
	}
	return true
}

func validManagementField(field ManagementFieldPolicy) bool {
	if !validManagementJSONPointerPattern(field.JSONPointer) || len(field.JSONPointer) > 320 || hasManagementControl(field.JSONPointer) ||
		field.MaximumBytes == 0 || field.MinimumBytes > field.MaximumBytes || field.MaximumBytes > 16<<20 ||
		!uniqueManagementValues(field.AllowedValues, 256, 512) || !uniqueManagementValues(field.AllowedSchemes, 16, 32) ||
		!uniqueManagementValues(field.AllowedOrigins, 64, 512) {
		return false
	}
	switch field.Kind {
	case ManagementContentEnum:
		return len(field.AllowedValues) > 0 && len(field.AllowedSchemes) == 0 && len(field.AllowedOrigins) == 0
	case ManagementContentURL:
		return len(field.AllowedValues) == 0 && uniqueManagementURLSchemes(field.AllowedSchemes) &&
			(!managementContains(field.AllowedSchemes, "http") || len(field.AllowedOrigins) != 0) &&
			(len(field.AllowedOrigins) == 0 || uniqueManagementOrigins(field.AllowedOrigins))
	case ManagementContentOpaqueID, ManagementContentPlainText, ManagementContentMarkdown, ManagementContentRichText,
		ManagementContentCode, ManagementContentTemplate, ManagementContentQuery, ManagementContentSecret:
		return len(field.AllowedValues) == 0 && len(field.AllowedSchemes) == 0 && len(field.AllowedOrigins) == 0
	default:
		return false
	}
}

func validManagementJSONPointerPattern(value string) bool {
	if !strings.HasPrefix(value, "/") || strings.HasSuffix(value, "/") || strings.Contains(value, "//") {
		return false
	}
	tokens := strings.Split(value[1:], "/")
	for tokenIndex, token := range tokens {
		if token == "**" {
			if tokenIndex != len(tokens)-1 {
				return false
			}
			continue
		}
		if token == "*" {
			continue
		}
		if token == "" || hasManagementControl(token) {
			return false
		}
		for index := 0; index < len(token); index++ {
			if token[index] != '~' {
				continue
			}
			index++
			if index >= len(token) || token[index] != '0' && token[index] != '1' {
				return false
			}
		}
	}
	return true
}

func validManagementIdentifier(value string, maximum int) bool {
	if len(value) == 0 || len(value) > maximum || !managementAlphaNumeric(value[0]) {
		return false
	}
	for index := 0; index < len(value); index++ {
		if !managementAlphaNumeric(value[index]) && !strings.ContainsRune("._:-", rune(value[index])) {
			return false
		}
	}
	return true
}

func validManagementPath(value string) bool {
	if !strings.HasPrefix(value, "/api/") || len(value) > 512 || strings.ContainsAny(value, "?#") ||
		strings.Contains(value, "//") || hasManagementControl(value) {
		return false
	}
	for _, segment := range strings.Split(value[1:], "/") {
		if strings.HasPrefix(segment, "{") && strings.HasSuffix(segment, "}") {
			parameter := segment[1 : len(segment)-1]
			if parameter == "" {
				return false
			}
			for index := 0; index < len(parameter); index++ {
				if !managementAlphaNumeric(parameter[index]) && parameter[index] != '_' {
					return false
				}
			}
			continue
		}
		if segment == "" || strings.ContainsAny(segment, "{}") {
			return false
		}
		for index := 0; index < len(segment); index++ {
			if !managementAlphaNumeric(segment[index]) && !strings.ContainsRune("-_.", rune(segment[index])) {
				return false
			}
		}
	}
	return true
}

func uniqueManagementIdentifiers(values []string, maximum int) bool {
	seen := make(map[string]struct{}, len(values))
	for _, value := range values {
		if !validManagementIdentifier(value, maximum) {
			return false
		}
		if _, duplicate := seen[value]; duplicate {
			return false
		}
		seen[value] = struct{}{}
	}
	return true
}

func uniqueManagementQueryParameters(values []string) bool {
	seen := make(map[string]struct{}, len(values))
	for _, value := range values {
		if value == "" || len(value) > 80 {
			return false
		}
		for index := 0; index < len(value); index++ {
			character := value[index]
			if character < 'a' || character > 'z' {
				if character < '0' || character > '9' {
					if character != '_' {
						return false
					}
				}
			}
		}
		if _, duplicate := seen[value]; duplicate {
			return false
		}
		seen[value] = struct{}{}
	}
	return true
}

func validManagementHTTPHeaderName(value string) bool {
	if value == "" || len(value) > 80 {
		return false
	}
	for index := 0; index < len(value); index++ {
		character := value[index]
		if managementAlphaNumeric(character) || strings.ContainsRune("!#$%&'*+-.^_`|~", rune(character)) {
			continue
		}
		return false
	}
	return true
}

func uniqueManagementOrigins(values []string) bool {
	if len(values) > 64 {
		return false
	}
	seen := make(map[string]struct{}, len(values))
	for _, value := range values {
		if !validManagementOrigin(value) {
			return false
		}
		if _, duplicate := seen[value]; duplicate {
			return false
		}
		seen[value] = struct{}{}
	}
	return true
}

func validManagementOrigin(value string) bool {
	if len(value) == 0 || len(value) > 512 || hasManagementControl(value) || !managementASCII(value) {
		return false
	}
	parts := strings.SplitN(value, "://", 2)
	if len(parts) != 2 || parts[0] != "http" && parts[0] != "https" || parts[1] == "" || strings.ContainsAny(parts[1], "/?#@") {
		return false
	}
	authority := parts[1]
	if strings.HasPrefix(authority, "[") {
		closing := strings.IndexByte(authority, ']')
		if closing < 2 || !validManagementIPv6Literal(authority[1:closing]) {
			return false
		}
		return validManagementOriginPort(authority[closing+1:]) && (parts[0] == "https" || authority[1:closing] == "::1")
	}
	host := authority
	if separator := strings.LastIndexByte(authority, ':'); separator >= 0 {
		host = authority[:separator]
		if !validManagementPort(authority[separator+1:]) {
			return false
		}
	}
	if host == "" || strings.HasPrefix(host, ".") || strings.HasPrefix(host, "-") || strings.HasSuffix(host, ".") ||
		strings.HasSuffix(host, "-") || strings.Contains(host, "..") {
		return false
	}
	for index := 0; index < len(host); index++ {
		if !managementAlphaNumeric(host[index]) && host[index] != '.' && host[index] != '-' {
			return false
		}
	}
	return parts[0] == "https" || host == "localhost" || host == "127.0.0.1"
}

func uniqueManagementURLSchemes(values []string) bool {
	if len(values) == 0 || len(values) > 2 {
		return false
	}
	seen := make(map[string]struct{}, len(values))
	for _, value := range values {
		if value != "https" && value != "http" {
			return false
		}
		if _, duplicate := seen[value]; duplicate {
			return false
		}
		seen[value] = struct{}{}
	}
	return true
}

func validManagementIPv6Literal(value string) bool {
	if value == "" {
		return false
	}
	for index := 0; index < len(value); index++ {
		character := value[index]
		if !managementHexDigit(character) && character != ':' && character != '.' {
			return false
		}
	}
	return true
}

func validManagementOriginPort(value string) bool {
	return value == "" || strings.HasPrefix(value, ":") && validManagementPort(value[1:])
}

func validManagementPort(value string) bool {
	if value == "" || len(value) > 5 {
		return false
	}
	port := 0
	for index := 0; index < len(value); index++ {
		if value[index] < '0' || value[index] > '9' {
			return false
		}
		port = port*10 + int(value[index]-'0')
	}
	return port > 0 && port <= 65535
}

func managementASCII(value string) bool {
	for index := 0; index < len(value); index++ {
		if value[index] > 0x7f {
			return false
		}
	}
	return true
}

func managementHexDigit(value byte) bool {
	return value >= '0' && value <= '9' || value >= 'a' && value <= 'f' || value >= 'A' && value <= 'F'
}

func uniqueManagementValues(values []string, maximumItems, maximumBytes int) bool {
	if len(values) > maximumItems {
		return false
	}
	seen := make(map[string]struct{}, len(values))
	for _, value := range values {
		if value == "" || len(value) > maximumBytes || hasManagementControl(value) {
			return false
		}
		if _, duplicate := seen[value]; duplicate {
			return false
		}
		seen[value] = struct{}{}
	}
	return true
}

func managementContains(values []string, expected string) bool {
	for _, value := range values {
		if value == expected {
			return true
		}
	}
	return false
}

func hasManagementControl(value string) bool {
	for _, character := range value {
		if character < 0x20 || character == 0x7f {
			return true
		}
	}
	return false
}

func managementAlphaNumeric(value byte) bool {
	return value >= 'a' && value <= 'z' || value >= 'A' && value <= 'Z' || value >= '0' && value <= '9'
}
