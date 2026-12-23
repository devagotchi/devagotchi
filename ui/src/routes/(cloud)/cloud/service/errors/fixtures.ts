// The answers Service › Errors' stories and tests show, typed against the generated observe types.
// Shaped as `engine/hub/src/ops/observe/errors/service.rs` writes them.

import { ApiError } from "../../../../../api/call.ts";
import type { ErrorPoint, ErrorRow, ErrorsAnswer } from "../../../../../api/generated/observe.ts";

const start = Date.parse("2026-12-23T09:00:00Z");
const at = (index: number, step: number) => new Date(start + index * step * 1000).toISOString().replace(".000Z", "Z");

const series = ["sign_in_required", "not_permitted", "error", "http_502", "invalid_request", "other"];

const points: ErrorPoint[] = Array.from({ length: 96 }, (_, index) => ({
  at: at(index, 900),
  counts: [index % 3, index % 11 === 0 ? 4 : 0, index === 60 ? 7 : index % 17 === 0 ? 1 : 0, index === 61 ? 5 : 0, index % 13 === 0 ? 2 : 0, index % 29 === 0 ? 1 : 0],
}));

const row = (fields: Partial<ErrorRow>): ErrorRow => ({
  at: "2026-12-23T15:02:11.204Z",
  request_id: "r-7c41aa08be71d3f2",
  surface: "http",
  place: "/api/v1/machines",
  code: "not_permitted",
  domain: "machines",
  status: 403,
  account: null,
  opens: true,
  ...fields,
});

export const rows: ErrorRow[] = [
  row({ at: "2026-12-23T15:04:52.010Z", request_id: "r-9f2c41aa08be71d3", surface: "mcp", place: "run", code: "machine_offline", domain: "mcp", status: 200 }),
  row({ at: "2026-12-23T15:03:40.551Z", request_id: null, place: "/api/v1/machines", code: "not_permitted", opens: false }),
  row({ at: "2026-12-23T15:02:11.204Z", request_id: "r-4bf92f3577b34da6", place: "/api/v1/dns/fix", code: "http_502", domain: "dns", status: 502, account: "acct_owner01" }),
  row({ at: "2026-12-23T14:58:03.900Z", request_id: "r-1d0e33b2c9a8f411", place: "/api/v1/identity/session", code: "sign_in_required", domain: "identity", status: 401 }),
  row({ at: "2026-12-23T14:51:47.120Z", request_id: "r-0b8a2f4471c9e6d0", place: "/auth/login", code: "invalid_request", domain: "auth", status: 400 }),
];

/** A day with a burst at three o'clock; one customer's row withheld. */
export const day: ErrorsAnswer = {
  hours: 24,
  step_seconds: 900,
  total: 214,
  failures: 19,
  codes: [
    { code: "sign_in_required", domain: "identity", surface: "http", count: 96, last_at: "2026-12-23T14:58:03.900Z" },
    { code: "not_permitted", domain: "machines", surface: "http", count: 36, last_at: "2026-12-23T15:03:40.551Z" },
    { code: "machine_offline", domain: "mcp", surface: "mcp", count: 31, last_at: "2026-12-23T15:04:52.010Z" },
    { code: "http_502", domain: "dns", surface: "http", count: 12, last_at: "2026-12-23T15:02:11.204Z" },
    { code: "invalid_request", domain: "auth", surface: "http", count: 16, last_at: "2026-12-23T14:51:47.120Z" },
  ],
  series,
  points,
  rows,
  withheld: 1,
  request: null,
  kept_days: 14,
};

/** Nothing refused or failed. */
export const quiet: ErrorsAnswer = { ...day, total: 0, failures: 0, codes: [], series: [], points: points.map((point) => ({ ...point, counts: [] })), rows: [], withheld: 0 };

/** One request id's errors. */
export const searched: ErrorsAnswer = { ...day, request: "r-4bf92f3577b34da6", rows: rows.filter((each) => each.request_id === "r-4bf92f3577b34da6"), withheld: 0 };

export const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud", 403);
export const notYet = new ApiError("not_available", "The Service pages are not available on this hub yet.", "/", 404);
