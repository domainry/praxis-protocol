package managementhttp

import (
	"net/http/httptest"
	"strings"
	"testing"

	protocol "github.com/domainry/praxis-protocol/go/v9"
)

func TestDecodeStrictJSONAppliesDeclaredFieldSemantics(t *testing.T) {
	policy := mutationPolicy()
	var input struct {
		Name string `json:"name"`
	}
	request := httptest.NewRequest(policyMethod(policy), policy.PathPattern, strings.NewReader(`{"name":"safe"}`))
	if err := DecodeStrictJSON(request, policy, &input); err != nil || input.Name != "safe" {
		t.Fatalf("input=%+v error=%v", input, err)
	}

	for name, testCase := range map[string]struct {
		body string
		code string
	}{
		"duplicate":  {`{"name":"safe","name":"other"}`, CodeBodyInvalid},
		"markup":     {`{"name":"<script>"}`, CodeBodyFieldInvalid},
		"undeclared": {`{"name":"safe","other":"value"}`, CodeBodyFieldUndeclared},
	} {
		t.Run(name, func(t *testing.T) {
			request := httptest.NewRequest(policyMethod(policy), policy.PathPattern, strings.NewReader(testCase.body))
			err := DecodeStrictJSON(request, policy, &struct {
				Name  string `json:"name"`
				Other string `json:"other"`
			}{})
			if DecodeErrorCode(err) != testCase.code {
				t.Fatalf("error=%v code=%s", err, DecodeErrorCode(err))
			}
		})
	}
}

func TestDecodeStrictJSONDoesNotTreatCodeAsHTML(t *testing.T) {
	policy := mutationPolicy()
	policy.Body.Fields[0].Kind = protocol.ManagementContentCode
	var input struct {
		Name string `json:"name"`
	}
	request := httptest.NewRequest(policyMethod(policy), policy.PathPattern, strings.NewReader(`{"name":"<script>alert(1)</script>"}`))
	if err := DecodeStrictJSON(request, policy, &input); err != nil {
		t.Fatal(err)
	}
}

func policyMethod(policy protocol.ManagementEndpointSecurityPolicy) string {
	return string(policy.Method)
}
