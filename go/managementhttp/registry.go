package managementhttp

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"sort"
	"strings"

	protocol "github.com/domainry/praxis-protocol/go/v9"
)

const (
	CodeRouteNotFound        = "management.route_not_found"
	CodeOriginRequired       = "management.origin_required"
	CodeOriginForbidden      = "management.origin_forbidden"
	CodePreflightInvalid     = "management.preflight_invalid"
	CodeRequestTargetInvalid = "management.request_target_invalid"
	CodeRequestShapeInvalid  = "management.request_shape_invalid"
	CodeAuthorizationInvalid = "management.authorization_invalid"
	CodeCSRFInvalid          = "management.csrf_invalid"
)

const maximumBearerBytes = 16 << 10

type Rejection struct {
	Status int
	Code   string
}

type RejectionWriter func(http.ResponseWriter, Rejection)

type PrincipalFacts struct {
	TenantID              string
	UserID                string
	AuthorizationRevision string
}

type RejectionEvent struct {
	PolicyID     string
	AuditEvent   string
	Method       string
	Reason       string
	OriginDigest string
	Principal    PrincipalFacts
}

type PrincipalFactsExtractor func(context.Context) PrincipalFacts

type RejectionObserver func(RejectionEvent)

type CSRFVerifier interface {
	VerifyManagementCSRF(*http.Request, protocol.ManagementEndpointSecurityPolicy, string) bool
}

type Config struct {
	Policies     []protocol.ManagementEndpointSecurityPolicy
	Reject       RejectionWriter
	Observe      RejectionObserver
	Principal    PrincipalFactsExtractor
	CSRFVerifier CSRFVerifier
}

type Registry struct {
	mux          *http.ServeMux
	matcher      *http.ServeMux
	policies     map[string]protocol.ManagementEndpointSecurityPolicy
	bound        map[string]struct{}
	reject       RejectionWriter
	observe      RejectionObserver
	principal    PrincipalFactsExtractor
	csrfVerifier CSRFVerifier
	sealed       bool
}

type policyContextKey struct{}

type policyMarker struct {
	policy protocol.ManagementEndpointSecurityPolicy
}

func (*policyMarker) ServeHTTP(http.ResponseWriter, *http.Request) {}

func New(config Config) (*Registry, error) {
	policies := clonePolicies(config.Policies)
	if err := (protocol.ManagementSecurityAPISchema{Policies: policies}).Validate(); err != nil {
		return nil, errors.New("management HTTP policy registry is invalid")
	}
	registry := &Registry{
		mux: http.NewServeMux(), matcher: http.NewServeMux(), policies: make(map[string]protocol.ManagementEndpointSecurityPolicy, len(policies)),
		bound: make(map[string]struct{}, len(policies)), reject: config.Reject, observe: config.Observe, principal: config.Principal,
		csrfVerifier: config.CSRFVerifier,
	}
	if registry.reject == nil {
		registry.reject = writeDefaultRejection
	}
	for _, policy := range policies {
		if policy.CredentialMode == protocol.ManagementCredentialCookieSession && registry.csrfVerifier == nil {
			return nil, errors.New("management HTTP cookie policy requires a CSRF verifier")
		}
		pattern := string(policy.Method) + " " + policy.PathPattern
		if err := registerPattern(registry.matcher, pattern, &policyMarker{policy: policy}); err != nil {
			return nil, errors.New("management HTTP route pattern is invalid")
		}
		registry.policies[policy.ID] = policy
	}
	return registry, nil
}

func (registry *Registry) Handle(policyID string, handler http.Handler) error {
	if registry == nil || handler == nil || registry.sealed {
		return errors.New("management HTTP endpoint is required")
	}
	policy, exists := registry.policies[policyID]
	if !exists {
		return errors.New("management HTTP endpoint policy is unknown")
	}
	if _, duplicate := registry.bound[policyID]; duplicate {
		return errors.New("management HTTP endpoint policy is already bound")
	}
	pattern := string(policy.Method) + " " + policy.PathPattern
	if err := registerPattern(registry.mux, pattern, registry.wrap(policy, handler)); err != nil {
		return errors.New("management HTTP endpoint route is invalid")
	}
	registry.bound[policyID] = struct{}{}
	return nil
}

func (registry *Registry) Handler() (http.Handler, error) {
	if registry == nil || len(registry.bound) != len(registry.policies) {
		return nil, errors.New("management HTTP policy registry has unbound endpoints")
	}
	registry.sealed = true
	return registry, nil
}

func (registry *Registry) ServeHTTP(response http.ResponseWriter, request *http.Request) {
	setSecurityHeaders(response.Header())
	if registry == nil || !registry.sealed {
		writeDefaultRejection(response, Rejection{Status: http.StatusServiceUnavailable, Code: "management.registry_incomplete"})
		return
	}
	if request == nil || request.URL == nil {
		registry.rejectRequest(response, request, unknownPolicy(), Rejection{Status: http.StatusBadRequest, Code: CodeRequestTargetInvalid})
		return
	}
	if request.Method == http.MethodOptions {
		registry.preflight(response, request)
		return
	}
	_, pattern := registry.mux.Handler(request)
	if pattern == "" {
		registry.rejectRequest(response, request, unknownPolicy(), Rejection{Status: http.StatusNotFound, Code: CodeRouteNotFound})
		return
	}
	registry.mux.ServeHTTP(response, request)
}

func PolicyFromContext(ctx context.Context) (protocol.ManagementEndpointSecurityPolicy, bool) {
	if ctx == nil {
		return protocol.ManagementEndpointSecurityPolicy{}, false
	}
	policy, ok := ctx.Value(policyContextKey{}).(protocol.ManagementEndpointSecurityPolicy)
	if !ok {
		return protocol.ManagementEndpointSecurityPolicy{}, false
	}
	return clonePolicies([]protocol.ManagementEndpointSecurityPolicy{policy})[0], true
}

func (registry *Registry) wrap(policy protocol.ManagementEndpointSecurityPolicy, next http.Handler) http.Handler {
	return http.HandlerFunc(func(response http.ResponseWriter, request *http.Request) {
		ctx := context.WithValue(request.Context(), policyContextKey{}, policy)
		request = request.WithContext(ctx)
		if rejection := authorizeOrigin(response, request, policy); rejection != nil {
			registry.rejectRequest(response, request, policy, *rejection)
			return
		}
		if rejection := validateRequestShape(request, policy); rejection != nil {
			registry.rejectRequest(response, request, policy, *rejection)
			return
		}
		if policy.CredentialMode == protocol.ManagementCredentialCookieSession {
			header := request.Header.Get(*policy.CSRFHeaderName)
			if !registry.csrfVerifier.VerifyManagementCSRF(request, policy, header) {
				registry.rejectRequest(response, request, policy, Rejection{Status: http.StatusForbidden, Code: CodeCSRFInvalid})
				return
			}
		}
		next.ServeHTTP(response, request)
	})
}

func (registry *Registry) preflight(response http.ResponseWriter, request *http.Request) {
	if request.ContentLength != 0 || hasPreflightBody(request) || len(request.TransferEncoding) != 0 ||
		len(request.Header.Values("Authorization")) != 0 || len(request.Header.Values("Cookie")) != 0 ||
		len(request.Header.Values("Content-Type")) != 0 || len(request.Header.Values("Content-Encoding")) != 0 ||
		len(request.Header.Values("Idempotency-Key")) != 0 || len(request.Header.Values("Access-Control-Request-Private-Network")) != 0 {
		registry.rejectRequest(response, request, unknownPolicy(), Rejection{Status: http.StatusForbidden, Code: CodePreflightInvalid})
		return
	}
	methods := request.Header.Values("Access-Control-Request-Method")
	if len(methods) != 1 {
		registry.rejectRequest(response, request, unknownPolicy(), Rejection{Status: http.StatusForbidden, Code: CodePreflightInvalid})
		return
	}
	probe := request.Clone(request.Context())
	probe.Method = strings.TrimSpace(methods[0])
	handler, pattern := registry.matcher.Handler(probe)
	marker, ok := handler.(*policyMarker)
	if pattern == "" || !ok || string(marker.policy.Method) != probe.Method {
		registry.rejectRequest(response, request, unknownPolicy(), Rejection{Status: http.StatusForbidden, Code: CodePreflightInvalid})
		return
	}
	policy := marker.policy
	ctx := context.WithValue(request.Context(), policyContextKey{}, policy)
	request = request.WithContext(ctx)
	if rejection := authorizeOrigin(response, request, policy); rejection != nil {
		registry.rejectRequest(response, request, policy, *rejection)
		return
	}
	expected := expectedPreflightHeaders(policy)
	requested, valid := requestedHeaderNames(request.Header.Values("Access-Control-Request-Headers"))
	if !valid || !equalStrings(requested, expected) {
		registry.rejectRequest(response, request, policy, Rejection{Status: http.StatusForbidden, Code: CodePreflightInvalid})
		return
	}
	response.Header().Set("Access-Control-Allow-Methods", string(policy.Method))
	if len(expected) != 0 {
		response.Header().Set("Access-Control-Allow-Headers", strings.Join(canonicalHeaderNames(expected), ", "))
	}
	response.Header().Set("Access-Control-Max-Age", "600")
	appendVary(response.Header(), "Access-Control-Request-Method")
	appendVary(response.Header(), "Access-Control-Request-Headers")
	response.WriteHeader(http.StatusNoContent)
}

func hasPreflightBody(request *http.Request) bool {
	if request == nil || request.Body == nil || request.Body == http.NoBody {
		return false
	}
	var probe [1]byte
	n, err := request.Body.Read(probe[:])
	return n > 0 || (err != nil && !errors.Is(err, io.EOF))
}

func authorizeOrigin(response http.ResponseWriter, request *http.Request, policy protocol.ManagementEndpointSecurityPolicy) *Rejection {
	values := request.Header.Values("Origin")
	if len(values) == 0 {
		if policy.CORS.RequireOrigin {
			return &Rejection{Status: http.StatusForbidden, Code: CodeOriginRequired}
		}
		return nil
	}
	if len(values) != 1 || values[0] != strings.TrimSpace(values[0]) || values[0] == "null" {
		return &Rejection{Status: http.StatusForbidden, Code: CodeOriginForbidden}
	}
	if policy.CORS.Mode != protocol.ManagementCORSExactOrigins || !contains(policy.CORS.AllowedOrigins, values[0]) {
		return &Rejection{Status: http.StatusForbidden, Code: CodeOriginForbidden}
	}
	response.Header().Set("Access-Control-Allow-Origin", values[0])
	if policy.CORS.AllowCredentials {
		response.Header().Set("Access-Control-Allow-Credentials", "true")
	}
	appendVary(response.Header(), "Origin")
	return nil
}

func validateRequestShape(request *http.Request, policy protocol.ManagementEndpointSecurityPolicy) *Rejection {
	if request.Method != string(policy.Method) || len(request.TransferEncoding) != 0 || len(request.Header.Values("Content-Encoding")) != 0 {
		return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
	}
	for _, header := range []string{
		"Forwarded", "X-Forwarded-For", "X-Forwarded-Host", "X-Forwarded-Proto", "X-Tenant-ID", "X-Domainry-Tenant-ID",
		"X-Praxis-Tenant-ID", "X-User-ID", "X-Domainry-User-ID", "X-Principal-ID", "X-Authorization-Revision", "DPoP",
		"Access-Control-Request-Method", "Access-Control-Request-Headers", "Access-Control-Request-Private-Network",
	} {
		if len(request.Header.Values(header)) != 0 {
			return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
		}
	}
	if !validQuery(request.URL.RawQuery, policy.AllowedQueryParameters) {
		return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestTargetInvalid}
	}
	read := policy.Method == protocol.ManagementMethodGet
	if read {
		if request.ContentLength != 0 || request.Body != nil && request.Body != http.NoBody || len(request.Header.Values("Content-Type")) != 0 ||
			len(request.Header.Values("Idempotency-Key")) != 0 || len(request.Header.Values("If-Match")) != 0 {
			return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
		}
	} else {
		if policy.Body.MaximumBytes == 0 {
			if request.ContentLength != 0 || request.Body != nil && request.Body != http.NoBody || len(request.Header.Values("Content-Type")) != 0 {
				return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
			}
		} else {
			contentTypes := request.Header.Values("Content-Type")
			if request.ContentLength < 1 || request.ContentLength > int64(policy.Body.MaximumBytes) || request.Body == nil || request.Body == http.NoBody ||
				len(contentTypes) != 1 || policy.Body.ContentType == nil || strings.ToLower(strings.TrimSpace(contentTypes[0])) != *policy.Body.ContentType {
				return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
			}
		}
		if policy.Idempotency == protocol.ManagementIdempotencyRequired {
			values := request.Header.Values("Idempotency-Key")
			if len(values) != 1 || !validIdentifier(values[0], 191) {
				return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
			}
		}
		versions := request.Header.Values("If-Match")
		if policy.ExpectedVersionRequired && (len(versions) != 1 || !validOpaqueHeader(versions[0])) ||
			!policy.ExpectedVersionRequired && len(versions) != 0 {
			return &Rejection{Status: http.StatusBadRequest, Code: CodeRequestShapeInvalid}
		}
	}
	if policy.CredentialMode == protocol.ManagementCredentialBearerOnly {
		if !validBearer(request.Header.Values("Authorization")) || len(request.Header.Values("Cookie")) != 0 {
			return &Rejection{Status: http.StatusUnauthorized, Code: CodeAuthorizationInvalid}
		}
	} else {
		if len(request.Header.Values("Authorization")) != 0 || len(request.Header.Values("Cookie")) != 1 || strings.TrimSpace(request.Header.Get("Cookie")) == "" {
			return &Rejection{Status: http.StatusUnauthorized, Code: CodeAuthorizationInvalid}
		}
		values := request.Header.Values(*policy.CSRFHeaderName)
		if len(values) != 1 || !validOpaqueHeader(values[0]) {
			return &Rejection{Status: http.StatusForbidden, Code: CodeCSRFInvalid}
		}
	}
	return nil
}

func validQuery(raw string, allowed []string) bool {
	if raw == "" {
		return true
	}
	values, err := url.ParseQuery(raw)
	if err != nil {
		return false
	}
	for key, entries := range values {
		if !contains(allowed, key) || len(entries) != 1 {
			return false
		}
	}
	return true
}

func validBearer(values []string) bool {
	if len(values) != 1 || strings.Contains(values[0], ",") || len(values[0]) > maximumBearerBytes {
		return false
	}
	parts := strings.Fields(values[0])
	return len(parts) == 2 && values[0] == parts[0]+" "+parts[1] && strings.EqualFold(parts[0], "Bearer") && validOpaqueHeader(parts[1])
}

func validOpaqueHeader(value string) bool {
	return value != "" && len(value) <= maximumBearerBytes && value == strings.TrimSpace(value) && !strings.ContainsAny(value, "\r\n\x00")
}

func validIdentifier(value string, maximum int) bool {
	if value == "" || value != strings.TrimSpace(value) || len(value) > maximum || !alphaNumeric(value[0]) {
		return false
	}
	for index := 0; index < len(value); index++ {
		if !alphaNumeric(value[index]) && !strings.ContainsRune("._:-", rune(value[index])) {
			return false
		}
	}
	return true
}

func expectedPreflightHeaders(policy protocol.ManagementEndpointSecurityPolicy) []string {
	values := []string{}
	if policy.CredentialMode == protocol.ManagementCredentialBearerOnly {
		values = append(values, "authorization")
	}
	if policy.Method != protocol.ManagementMethodGet {
		if policy.Body.MaximumBytes > 0 {
			values = append(values, "content-type")
		}
		if policy.Idempotency == protocol.ManagementIdempotencyRequired {
			values = append(values, "idempotency-key")
		}
		if policy.ExpectedVersionRequired {
			values = append(values, "if-match")
		}
	}
	if policy.CSRFHeaderName != nil {
		values = append(values, strings.ToLower(*policy.CSRFHeaderName))
	}
	sort.Strings(values)
	return values
}

func requestedHeaderNames(values []string) ([]string, bool) {
	if len(values) == 0 {
		return []string{}, true
	}
	seen := map[string]struct{}{}
	result := []string{}
	for _, value := range values {
		for _, entry := range strings.Split(value, ",") {
			entry = strings.ToLower(strings.TrimSpace(entry))
			if entry == "" {
				return nil, false
			}
			if _, duplicate := seen[entry]; duplicate {
				return nil, false
			}
			seen[entry] = struct{}{}
			result = append(result, entry)
		}
	}
	sort.Strings(result)
	return result, true
}

func canonicalHeaderNames(values []string) []string {
	result := make([]string, len(values))
	for index, value := range values {
		result[index] = http.CanonicalHeaderKey(value)
	}
	return result
}

func registerPattern(mux *http.ServeMux, pattern string, handler http.Handler) (err error) {
	defer func() {
		if recover() != nil {
			err = errors.New("invalid HTTP route pattern")
		}
	}()
	mux.Handle(pattern, handler)
	return nil
}

func clonePolicies(source []protocol.ManagementEndpointSecurityPolicy) []protocol.ManagementEndpointSecurityPolicy {
	result := make([]protocol.ManagementEndpointSecurityPolicy, len(source))
	for index, policy := range source {
		policy.Assurance.RequiredAMR = append([]string(nil), policy.Assurance.RequiredAMR...)
		policy.CORS.AllowedOrigins = append([]string(nil), policy.CORS.AllowedOrigins...)
		policy.AllowedQueryParameters = append([]string(nil), policy.AllowedQueryParameters...)
		policy.Body.Fields = append([]protocol.ManagementFieldPolicy(nil), policy.Body.Fields...)
		for fieldIndex := range policy.Body.Fields {
			field := &policy.Body.Fields[fieldIndex]
			field.AllowedValues = append([]string(nil), field.AllowedValues...)
			field.AllowedSchemes = append([]string(nil), field.AllowedSchemes...)
			field.AllowedOrigins = append([]string(nil), field.AllowedOrigins...)
		}
		result[index] = policy
	}
	return result
}

func unknownPolicy() protocol.ManagementEndpointSecurityPolicy {
	return protocol.ManagementEndpointSecurityPolicy{ID: "management.unknown"}
}

func (registry *Registry) rejectRequest(
	response http.ResponseWriter,
	request *http.Request,
	policy protocol.ManagementEndpointSecurityPolicy,
	rejection Rejection,
) {
	if registry.observe != nil {
		event := RejectionEvent{PolicyID: policy.ID, AuditEvent: policy.Audit.RejectionEvent, Reason: rejection.Code}
		if request != nil {
			event.Method = request.Method
			if registry.principal != nil {
				event.Principal = registry.principal(request.Context())
			}
			if origin := request.Header.Get("Origin"); origin != "" {
				digest := sha256.Sum256([]byte(origin))
				event.OriginDigest = hex.EncodeToString(digest[:])
			}
		}
		registry.observe(event)
	}
	registry.reject(response, rejection)
}

func writeDefaultRejection(response http.ResponseWriter, rejection Rejection) {
	if rejection.Status == http.StatusUnauthorized {
		response.Header().Set("WWW-Authenticate", "Bearer")
	}
	response.Header().Set("Content-Type", "application/json")
	response.WriteHeader(rejection.Status)
	_ = json.NewEncoder(response).Encode(map[string]string{"error": rejection.Code})
}

func setSecurityHeaders(header http.Header) {
	header.Set("Cache-Control", "no-store")
	header.Set("Content-Security-Policy", "default-src 'none'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'")
	header.Set("Cross-Origin-Resource-Policy", "same-site")
	header.Set("Permissions-Policy", "camera=(), geolocation=(), microphone=()")
	header.Set("Referrer-Policy", "no-referrer")
	header.Set("X-Content-Type-Options", "nosniff")
	header.Set("X-Frame-Options", "DENY")
}

func appendVary(header http.Header, value string) {
	for _, current := range header.Values("Vary") {
		for _, entry := range strings.Split(current, ",") {
			if strings.EqualFold(strings.TrimSpace(entry), value) {
				return
			}
		}
	}
	header.Add("Vary", value)
}

func contains(values []string, expected string) bool {
	for _, value := range values {
		if value == expected {
			return true
		}
	}
	return false
}

func equalStrings(left, right []string) bool {
	if len(left) != len(right) {
		return false
	}
	for index := range left {
		if left[index] != right[index] {
			return false
		}
	}
	return true
}

func alphaNumeric(value byte) bool {
	return value >= 'a' && value <= 'z' || value >= 'A' && value <= 'Z' || value >= '0' && value <= '9'
}
