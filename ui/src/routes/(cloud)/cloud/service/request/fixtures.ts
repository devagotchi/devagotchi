// The answers Service › A request's stories and tests show, typed against the generated observe
// types. Shaped as `engine/hub/src/ops/observe/traces/http.rs` writes them.

import { ApiError } from "../../../../../api/call.ts";
import type { RequestAnswer } from "../../../../../api/generated/observe.ts";

/** An AI tool call that went to a machine and failed there. */
export const failed: RequestAnswer = {
  request_id: "r-9f2c41aa08be71d3",
  at: "2026-12-23T15:04:52.010Z",
  duration_ms: 48.2,
  method: "POST",
  route: "/mcp",
  status: 200,
  kept: "error",
  account: "acct_4f0c2a9e71b3",
  spans: [
    { name: "POST /mcp", kind: "request", start_ms: 0, duration_ms: 48.2, depth: 0, fields: [{ name: "http.response.status_code", value: "200" }], whole: false },
    { name: "SELECT auth_sessions", kind: "query", start_ms: 0.6, duration_ms: 1.8, depth: 1, fields: [{ name: "db.operation.name", value: "SELECT" }, { name: "db.collection.name", value: "auth_sessions" }], whole: false },
    { name: "run", kind: "tool", start_ms: 3.1, duration_ms: 41.5, depth: 1, fields: [{ name: "tool", value: "run" }, { name: "outcome", value: "error" }], whole: false },
    { name: "link", kind: "hop", start_ms: 4.4, duration_ms: 38.9, depth: 2, fields: [], whole: true },
    { name: "machine", kind: "hop", start_ms: 6.9, duration_ms: 33.9, depth: 3, fields: [], whole: true },
    { name: "broker", kind: "hop", start_ms: 12.0, duration_ms: 23.7, depth: 4, fields: [], whole: true },
    { name: "api.example.com", kind: "outside", start_ms: 40.2, duration_ms: 3.6, depth: 2, fields: [{ name: "server.address", value: "api.example.com" }, { name: "http.response.status_code", value: "502" }], whole: false },
    { name: "INSERT audit_entries", kind: "query", start_ms: 45.1, duration_ms: 2.2, depth: 1, fields: [{ name: "db.operation.name", value: "INSERT" }, { name: "db.collection.name", value: "audit_entries" }], whole: false },
  ],
  lines: [
    { at_ms: 3.3, level: "info", target: "hub", message: "routing the call to a machine", fields: [{ name: "machine", value: "desk" }] },
    { at_ms: 44.0, level: "warn", target: "hub", message: "the machine refused the command", fields: [{ name: "code", value: "machine_offline" }, { name: "token", value: "<redacted>" }] },
    { at_ms: 46.4, level: "info", target: "hub", message: "call", fields: [{ name: "tool", value: "run" }, { name: "ms", value: "41.5" }, { name: "outcome", value: "error" }] },
  ],
  dropped: 0,
  kept_hours: 72,
};

/** A request kept by the sample, nobody signed in, nothing logged. */
export const sampled: RequestAnswer = {
  ...failed,
  request_id: "r-1d0e33b2c9a8f411",
  method: "GET",
  route: "/api/v1/identity/session",
  status: 200,
  duration_ms: 3.9,
  kept: "sampled",
  account: null,
  spans: [
    { name: "GET /api/v1/identity/session", kind: "request", start_ms: 0, duration_ms: 3.9, depth: 0, fields: [], whole: false },
    { name: "SELECT flags_rules", kind: "query", start_ms: 0.4, duration_ms: 0.7, depth: 1, fields: [], whole: false },
  ],
  lines: [],
};

export const notKept = new ApiError(
  "request_not_kept",
  "No request with this id is kept here: it was not kept (most requests are sampled), its 3 days are over, or it is a customer's you may not open.",
  "/cloud/service/request",
  404,
);
export const notYet = new ApiError("not_available", "The Service pages are not available on this hub yet.", "/", 404);
