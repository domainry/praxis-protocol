package managementhttp

import (
	"bytes"
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"net/url"
	"strings"
	"unicode"

	protocol "github.com/domainry/praxis-protocol/go/v9"
)

const (
	CodeBodyInvalid            = "management.body_invalid"
	CodeBodyFieldInvalid       = "management.body_field_invalid"
	CodeBodyFieldUndeclared    = "management.body_field_undeclared"
	CodeRichTextPolicyRequired = "management.rich_text_policy_required"
)

type DecodeError struct {
	code string
}

func (value *DecodeError) Error() string { return value.code }

func DecodeErrorCode(err error) string {
	var target *DecodeError
	if errors.As(err, &target) {
		return target.code
	}
	return CodeBodyInvalid
}

func DecodeStrictJSON(request *http.Request, policy protocol.ManagementEndpointSecurityPolicy, target any) error {
	if request == nil || target == nil || policy.Body.ContentType == nil || !policy.Body.StrictJSON || policy.Body.MaximumBytes == 0 {
		return decodeError(CodeBodyInvalid)
	}
	content, err := io.ReadAll(io.LimitReader(request.Body, int64(policy.Body.MaximumBytes)+1))
	if err != nil || len(content) == 0 || uint64(len(content)) > policy.Body.MaximumBytes || int64(len(content)) != request.ContentLength {
		return decodeError(CodeBodyInvalid)
	}
	defer clear(content)
	if rejectDuplicateJSONNames(content) != nil {
		return decodeError(CodeBodyInvalid)
	}
	var raw any
	rawDecoder := json.NewDecoder(bytes.NewReader(content))
	rawDecoder.UseNumber()
	if err := rawDecoder.Decode(&raw); err != nil {
		return decodeError(CodeBodyInvalid)
	}
	if err := validateBodyFields(raw, policy.Body.Fields); err != nil {
		return err
	}
	decoder := json.NewDecoder(bytes.NewReader(content))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(target); err != nil {
		return decodeError(CodeBodyInvalid)
	}
	if err := decoder.Decode(&struct{}{}); !errors.Is(err, io.EOF) {
		return decodeError(CodeBodyInvalid)
	}
	return nil
}

func validateBodyFields(raw any, fields []protocol.ManagementFieldPolicy) error {
	stringsByPointer := map[string]string{}
	collectStrings(raw, "", stringsByPointer)
	for pointer := range stringsByPointer {
		matches := 0
		for _, field := range fields {
			if managementJSONPointerMatches(field.JSONPointer, pointer) {
				matches++
			}
		}
		if matches != 1 {
			return decodeError(CodeBodyFieldUndeclared)
		}
	}
	for _, field := range fields {
		values := valuesAtJSONPointerPattern(raw, field.JSONPointer)
		if len(values) == 0 {
			if field.Required {
				return decodeError(CodeBodyFieldInvalid)
			}
			continue
		}
		for _, rawValue := range values {
			value, stringValue := rawValue.(string)
			if !stringValue {
				return decodeError(CodeBodyFieldInvalid)
			}
			if err := validateStringField(value, field); err != nil {
				return err
			}
		}
	}
	return nil
}

func collectStrings(value any, pointer string, result map[string]string) {
	switch typed := value.(type) {
	case string:
		result[pointer] = typed
	case map[string]any:
		for key, nested := range typed {
			collectStrings(nested, pointer+"/"+escapeJSONPointer(key), result)
		}
	case []any:
		for index, nested := range typed {
			collectStrings(nested, pointer+"/"+jsonNumber(index), result)
		}
	}
}

func validateStringField(value string, field protocol.ManagementFieldPolicy) error {
	size := uint64(len(value))
	if size < field.MinimumBytes || size > field.MaximumBytes {
		return decodeError(CodeBodyFieldInvalid)
	}
	if value == "" && !field.Required && field.MinimumBytes == 0 {
		return nil
	}
	switch field.Kind {
	case protocol.ManagementContentOpaqueID:
		if !validIdentifier(value, int(field.MaximumBytes)) {
			return decodeError(CodeBodyFieldInvalid)
		}
	case protocol.ManagementContentEnum:
		if !contains(field.AllowedValues, value) {
			return decodeError(CodeBodyFieldInvalid)
		}
	case protocol.ManagementContentPlainText:
		if strings.ContainsAny(value, "<>") || hasUnicodeControl(value) {
			return decodeError(CodeBodyFieldInvalid)
		}
	case protocol.ManagementContentURL:
		if !validManagedURL(value, field) {
			return decodeError(CodeBodyFieldInvalid)
		}
	case protocol.ManagementContentMarkdown, protocol.ManagementContentRichText:
		return decodeError(CodeRichTextPolicyRequired)
	case protocol.ManagementContentCode, protocol.ManagementContentTemplate, protocol.ManagementContentQuery, protocol.ManagementContentSecret:
	default:
		return decodeError(CodeBodyFieldInvalid)
	}
	return nil
}

func validManagedURL(value string, field protocol.ManagementFieldPolicy) bool {
	if hasUnicodeControl(value) || containsEncodedControl(value) || value != strings.TrimSpace(value) {
		return false
	}
	parsed, err := url.Parse(value)
	if err != nil || parsed.Scheme == "" || parsed.Host == "" || parsed.User != nil || parsed.Scheme != strings.ToLower(parsed.Scheme) ||
		!contains(field.AllowedSchemes, parsed.Scheme) {
		return false
	}
	if len(field.AllowedOrigins) == 0 {
		return true
	}
	host := strings.ToLower(parsed.Hostname())
	if host == "" {
		return false
	}
	originHost := host
	if strings.Contains(host, ":") {
		originHost = "[" + host + "]"
	}
	if port := parsed.Port(); port != "" {
		originHost += ":" + port
	}
	return contains(field.AllowedOrigins, parsed.Scheme+"://"+originHost)
}

func containsEncodedControl(value string) bool {
	for index := 0; index+2 < len(value); index++ {
		if value[index] != '%' {
			continue
		}
		high, highOK := hexadecimal(value[index+1])
		low, lowOK := hexadecimal(value[index+2])
		if highOK && lowOK {
			decoded := high<<4 | low
			if decoded < 0x20 || decoded == 0x7f {
				return true
			}
		}
	}
	return false
}

func hasUnicodeControl(value string) bool {
	for _, character := range value {
		if unicode.IsControl(character) {
			return true
		}
	}
	return false
}

func rejectDuplicateJSONNames(value []byte) error {
	decoder := json.NewDecoder(bytes.NewReader(value))
	var walk func() error
	walk = func() error {
		token, err := decoder.Token()
		if err != nil {
			return err
		}
		delimiter, compound := token.(json.Delim)
		if !compound {
			return nil
		}
		switch delimiter {
		case '{':
			seen := map[string]struct{}{}
			for decoder.More() {
				nameToken, err := decoder.Token()
				if err != nil {
					return err
				}
				name, ok := nameToken.(string)
				if !ok {
					return errors.New("invalid JSON name")
				}
				if _, duplicate := seen[name]; duplicate {
					return errors.New("duplicate JSON name")
				}
				seen[name] = struct{}{}
				if err := walk(); err != nil {
					return err
				}
			}
		case '[':
			for decoder.More() {
				if err := walk(); err != nil {
					return err
				}
			}
		default:
			return errors.New("invalid JSON delimiter")
		}
		_, err = decoder.Token()
		return err
	}
	if err := walk(); err != nil {
		return err
	}
	if _, err := decoder.Token(); !errors.Is(err, io.EOF) {
		return errors.New("trailing JSON data")
	}
	return nil
}

func escapeJSONPointer(value string) string {
	return strings.ReplaceAll(strings.ReplaceAll(value, "~", "~0"), "/", "~1")
}

func managementJSONPointerMatches(pattern, pointer string) bool {
	patterns := strings.Split(strings.TrimPrefix(pattern, "/"), "/")
	pointers := strings.Split(strings.TrimPrefix(pointer, "/"), "/")
	if patterns[len(patterns)-1] == "**" {
		prefix := patterns[:len(patterns)-1]
		if len(pointers) <= len(prefix) {
			return false
		}
		for index := range prefix {
			if prefix[index] == "*" {
				if _, valid := decimalIndex(pointers[index]); !valid {
					return false
				}
				continue
			}
			if prefix[index] != pointers[index] {
				return false
			}
		}
		return true
	}
	if len(patterns) != len(pointers) {
		return false
	}
	for index := range patterns {
		if patterns[index] == "*" {
			if _, valid := decimalIndex(pointers[index]); !valid {
				return false
			}
			continue
		}
		if patterns[index] != pointers[index] {
			return false
		}
	}
	return true
}

func valuesAtJSONPointerPattern(value any, pointer string) []any {
	tokens := strings.Split(strings.TrimPrefix(pointer, "/"), "/")
	current := []any{value}
	for _, encoded := range tokens {
		next := []any{}
		if encoded == "**" {
			for _, candidate := range current {
				collectStringValues(candidate, &next)
			}
			return next
		}
		for _, candidate := range current {
			if encoded == "*" {
				if array, ok := candidate.([]any); ok {
					next = append(next, array...)
				}
				continue
			}
			token := strings.ReplaceAll(strings.ReplaceAll(encoded, "~1", "/"), "~0", "~")
			switch typed := candidate.(type) {
			case map[string]any:
				if nested, exists := typed[token]; exists {
					next = append(next, nested)
				}
			case []any:
				if index, valid := decimalIndex(token); valid && index < len(typed) {
					next = append(next, typed[index])
				}
			}
		}
		current = next
	}
	return current
}

func collectStringValues(value any, result *[]any) {
	switch typed := value.(type) {
	case string:
		*result = append(*result, typed)
	case map[string]any:
		for _, nested := range typed {
			collectStringValues(nested, result)
		}
	case []any:
		for _, nested := range typed {
			collectStringValues(nested, result)
		}
	}
}

func jsonNumber(value int) string {
	if value == 0 {
		return "0"
	}
	buffer := [20]byte{}
	index := len(buffer)
	for value > 0 {
		index--
		buffer[index] = byte(value%10) + '0'
		value /= 10
	}
	return string(buffer[index:])
}

func decimalIndex(value string) (int, bool) {
	if value == "" || len(value) > 1 && value[0] == '0' {
		return 0, false
	}
	result := 0
	for index := 0; index < len(value); index++ {
		if value[index] < '0' || value[index] > '9' {
			return 0, false
		}
		result = result*10 + int(value[index]-'0')
		if result > 1_000_000 {
			return 0, false
		}
	}
	return result, true
}

func hexadecimal(value byte) (byte, bool) {
	switch {
	case value >= '0' && value <= '9':
		return value - '0', true
	case value >= 'a' && value <= 'f':
		return value - 'a' + 10, true
	case value >= 'A' && value <= 'F':
		return value - 'A' + 10, true
	default:
		return 0, false
	}
}

func decodeError(code string) error {
	return &DecodeError{code: code}
}
