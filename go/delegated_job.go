package praxisprotocol

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strconv"
	"strings"
	"time"
)

// CreateDelegatedJobRequest is the typed J01 contract for asynchronously delegating
// a coding job to Control (never carries local paths, executables, tokens, or gateway URLs).
type CreateDelegatedJobRequest struct {
	ProjectID         string `json:"projectId"`
	WorkspaceID       string `json:"workspaceId,omitempty"`
	TargetEnvironment string `json:"targetEnvironment,omitempty"`
	TargetCLI         string `json:"targetCli"`
	ModelRoute        string `json:"modelRoute,omitempty"`
	Prompt            string `json:"prompt"`
	ParentJobID       string `json:"parentJobId,omitempty"`
	CallerAgentID     string `json:"callerAgentId,omitempty"`
	IdempotencyKey    string `json:"idempotencyKey"`
	DeadlineSeconds   int64  `json:"deadlineSeconds,omitempty"`
	EstimatedCents    uint64 `json:"estimatedCents,omitempty"`
}

type DelegatedJobEventDTO struct {
	Seq       uint64    `json:"seq"`
	Kind      string    `json:"kind"`
	Summary   string    `json:"summary"`
	CreatedAt time.Time `json:"createdAt"`
}

type DelegatedArtifactRefDTO struct {
	ArtifactID      string   `json:"artifactId"`
	Kind            string   `json:"kind"`
	RedactedSummary string   `json:"redactedSummary"`
	Content         string   `json:"content,omitempty"`
	AllowedReaders  []string `json:"allowedReaders"`
}

type DelegatedJobDTO struct {
	JobID             string                    `json:"jobId"`
	RootJobID         string                    `json:"rootJobId"`
	ParentJobID       string                    `json:"parentJobId,omitempty"`
	Depth             int                       `json:"depth"`
	TenantID          string                    `json:"tenantId"`
	CallerAgentID     string                    `json:"callerAgentId"`
	AuthorizingUserID string                    `json:"authorizingUserId"`
	WorkspaceID       string                    `json:"workspaceId"`
	ProjectID         string                    `json:"projectId"`
	ExecutionTargetID string                    `json:"executionTargetId"`
	SessionID         string                    `json:"sessionId"`
	RunID             string                    `json:"runId"`
	TargetCLI         string                    `json:"targetCli"`
	ModelRoute        string                    `json:"modelRoute"`
	Prompt            string                    `json:"prompt"`
	IdempotencyKey    string                    `json:"idempotencyKey"`
	Status            string                    `json:"status"`
	Attempt           uint32                    `json:"attempt"`
	LeaseRevision     uint64                    `json:"leaseRevision"`
	ClaimedByExecutor string                    `json:"claimedByExecutor,omitempty"`
	RequireApproval   bool                      `json:"requireApproval"`
	Events            []DelegatedJobEventDTO    `json:"events"`
	Artifacts         []DelegatedArtifactRefDTO `json:"artifacts,omitempty"`
	StopReason        string                    `json:"stopReason,omitempty"`
	EstimatedCents    uint64                    `json:"estimatedCents"`
	CreatedAt         time.Time                 `json:"createdAt"`
	Deadline          time.Time                 `json:"deadline"`
	UpdatedAt         time.Time                 `json:"updatedAt"`
}

type DelegatedJobEventsResponse struct {
	JobID  string                 `json:"jobId"`
	Events []DelegatedJobEventDTO `json:"events"`
}

// DelegatedJobClient is the official typed SDK client for J01/J08 delegated coding jobs.
type DelegatedJobClient struct {
	BaseURL     string
	BearerToken string
	HTTPClient  *http.Client
}

func (c *DelegatedJobClient) client() *http.Client {
	if c.HTTPClient != nil {
		return c.HTTPClient
	}
	return &http.Client{Timeout: 30 * time.Second}
}

func (c *DelegatedJobClient) doJSON(ctx context.Context, method, path string, in any, out any) error {
	var body io.Reader
	if in != nil {
		raw, err := json.Marshal(in)
		if err != nil {
			return err
		}
		body = bytes.NewReader(raw)
	}
	url := strings.TrimRight(c.BaseURL, "/") + "/api/code/v1" + path
	req, err := http.NewRequestWithContext(ctx, method, url, body)
	if err != nil {
		return err
	}
	if in != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	if tok := strings.TrimSpace(c.BearerToken); tok != "" {
		req.Header.Set("Authorization", "Bearer "+tok)
	}
	resp, err := c.client().Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	rawResp, err := io.ReadAll(io.LimitReader(resp.Body, 4<<20))
	if err != nil {
		return err
	}
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return fmt.Errorf("delegated job API %s %s failed: HTTP %d: %s", method, path, resp.StatusCode, strings.TrimSpace(string(rawResp)))
	}
	if out != nil && len(rawResp) > 0 {
		return json.Unmarshal(rawResp, out)
	}
	return nil
}

func (c *DelegatedJobClient) Create(ctx context.Context, req CreateDelegatedJobRequest) (DelegatedJobDTO, error) {
	var out DelegatedJobDTO
	err := c.doJSON(ctx, http.MethodPost, "/delegated-jobs", req, &out)
	return out, err
}

func (c *DelegatedJobClient) Get(ctx context.Context, jobID string) (DelegatedJobDTO, error) {
	var out DelegatedJobDTO
	err := c.doJSON(ctx, http.MethodGet, "/delegated-jobs/"+jobID, nil, &out)
	return out, err
}

func (c *DelegatedJobClient) ListEventsAfter(ctx context.Context, jobID string, afterSeq uint64) (DelegatedJobEventsResponse, error) {
	var out DelegatedJobEventsResponse
	err := c.doJSON(ctx, http.MethodGet, "/delegated-jobs/"+jobID+"/events/"+strconv.FormatUint(afterSeq, 10), nil, &out)
	return out, err
}

func (c *DelegatedJobClient) Cancel(ctx context.Context, jobID, reason string) ([]string, error) {
	var out struct {
		CancelledJobIDs []string `json:"cancelledJobIds"`
	}
	err := c.doJSON(ctx, http.MethodPost, "/delegated-jobs/"+jobID+"/cancel", map[string]string{"reason": reason}, &out)
	return out.CancelledJobIDs, err
}

func (c *DelegatedJobClient) GrantArtifactReader(ctx context.Context, jobID, artifactID, readerID string) error {
	return c.doJSON(ctx, http.MethodPost, "/delegated-jobs/"+jobID+"/artifacts/"+artifactID+"/grant", map[string]string{"readerId": readerID}, nil)
}

func (c *DelegatedJobClient) ReadArtifact(ctx context.Context, jobID, artifactID string) (DelegatedArtifactRefDTO, error) {
	var out DelegatedArtifactRefDTO
	err := c.doJSON(ctx, http.MethodGet, "/delegated-jobs/"+jobID+"/artifacts/"+artifactID, nil, &out)
	return out, err
}
