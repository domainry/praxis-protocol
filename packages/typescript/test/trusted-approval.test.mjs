import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import { trustedApprovalSigningPayload } from "../dist/index.js";

const fixture = JSON.parse(await readFile(new URL("../../../fixtures/trusted-approval-signing-v2.json", import.meta.url), "utf8"));

test("trusted approval signing payload matches the cross-language fixture", () => {
  const payload = new TextDecoder().decode(trustedApprovalSigningPayload(fixture.challenge));
  assert.equal(payload, fixture.expectedPayload);
});

test("trusted approval signing payload rejects ambiguous or unbounded challenges", () => {
  assert.throws(() => trustedApprovalSigningPayload({ ...fixture.challenge, toolRequestDigest: "A".repeat(64) }), TypeError);
  assert.throws(() => trustedApprovalSigningPayload({ ...fixture.challenge, expiresAt: fixture.challenge.issuedAt + 120_001 }), TypeError);
  assert.throws(() => trustedApprovalSigningPayload({ ...fixture.challenge, policyRevision: "policy revision" }), TypeError);
});
