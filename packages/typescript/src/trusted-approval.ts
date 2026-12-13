import type { TrustedApprovalChallenge } from "./generated.js";

const TRUSTED_APPROVAL_CONTEXT = "praxis-trusted-approval-v2";
const IDENTIFIER = /^[A-Za-z0-9][A-Za-z0-9._:-]{0,190}$/;
const DIGEST = /^[a-f0-9]{64}$/;
const MAXIMUM_TTL_MILLIS = 2 * 60 * 1000;

export function trustedApprovalSigningPayload(challenge: TrustedApprovalChallenge): Uint8Array {
  validateChallenge(challenge);
  const canonical = {
    challengeId: challenge.challengeId,
    approvalId: challenge.approvalId,
    expectedVersion: challenge.expectedVersion,
    workspaceId: challenge.workspaceId,
    runId: challenge.runId,
    toolRequestDigest: challenge.toolRequestDigest,
    policyRevision: challenge.policyRevision,
    decision: challenge.decision,
    issuedAt: challenge.issuedAt,
    expiresAt: challenge.expiresAt,
  } satisfies TrustedApprovalChallenge;
  return new TextEncoder().encode(`${JSON.stringify(canonical)}\n${TRUSTED_APPROVAL_CONTEXT}`);
}

function validateChallenge(value: TrustedApprovalChallenge): void {
  if (!IDENTIFIER.test(value.challengeId) || !IDENTIFIER.test(value.approvalId) ||
      !IDENTIFIER.test(value.workspaceId) || !IDENTIFIER.test(value.runId) ||
      !DIGEST.test(value.toolRequestDigest) || !IDENTIFIER.test(value.policyRevision) ||
      (value.decision !== "approve" && value.decision !== "deny") ||
      !nonNegativeInteger(value.expectedVersion) || !positiveInteger(value.issuedAt) ||
      !positiveInteger(value.expiresAt) || value.expiresAt <= value.issuedAt ||
      value.expiresAt - value.issuedAt > MAXIMUM_TTL_MILLIS) {
    throw new TypeError("Trusted approval challenge is invalid");
  }
}

function nonNegativeInteger(value: number): boolean {
  return Number.isSafeInteger(value) && value >= 0;
}

function positiveInteger(value: number): boolean {
  return Number.isSafeInteger(value) && value > 0;
}
