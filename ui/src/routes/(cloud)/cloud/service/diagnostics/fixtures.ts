// The answers Service › Diagnostics' stories and tests show, typed against the generated observe
// types. Shaped as `engine/hub/src/ops/observe/levels/http.rs` writes them.

import { ApiError } from "../../../../../api/call.ts";
import type { LevelsAnswer, Window } from "../../../../../api/generated/observe.ts";

const window = (fields: Partial<Window>): Window => ({
  id: "1",
  level: 2,
  account: "acct_4f0c2a9e71b3",
  account_name: "Sam Rivera",
  by: "acct_support01",
  by_name: "Ana (support)",
  started_at: "2026-12-23T14:00:00Z",
  ends_at: "2026-12-24T14:00:00Z",
  ended_at: null,
  ended_by: null,
  yours: false,
  ...fields,
});

/** An operator's view: sending to Grafana Cloud, one customer at level 2, the hub at debug. */
export const busy: LevelsAnswer = {
  service: {
    on: true,
    sending: true,
    target: "otlp-gateway-prod-eu-west-2.grafana.net",
    from: "Grafana Cloud",
    changed_by: null,
    changed_at: null,
    can_change: true,
    flag: "observe.service",
  },
  advanced: [window({}), window({ id: "2", account: "acct_owner01", account_name: "Jesse", by: "acct_owner01", by_name: "Jesse", ends_at: "2026-12-23T20:00:00Z", yours: true })],
  debug: window({ id: "3", level: 3, account: null, account_name: null, by: "acct_owner01", by_name: "Jesse", started_at: "2026-12-23T15:00:00Z", ends_at: "2026-12-23T15:30:00Z", yours: true }),
  ended: [
    window({ id: "0", ended_at: "2026-12-22T18:10:00Z", ended_by: "acct_support01", started_at: "2026-12-22T17:00:00Z", ends_at: "2026-12-23T17:00:00Z" }),
    window({ id: "-1", level: 3, account: null, account_name: null, started_at: "2026-12-21T09:00:00Z", ends_at: "2026-12-21T10:00:00Z" }),
  ],
  can_advance: true,
  can_debug: true,
  advanced_most_hours: 24,
  debug_most_minutes: 60,
  traces_kept_hours: 72,
  sample: 0.1,
};

/** Nothing turned up, no telemetry provider, as Read-only sees it: nothing to change. */
export const readOnly: LevelsAnswer = {
  ...busy,
  service: { ...busy.service, sending: false, target: null, from: null, can_change: false },
  advanced: [],
  debug: null,
  ended: [],
  can_advance: false,
  can_debug: false,
};

/** Paused by the operator. */
export const paused: LevelsAnswer = {
  ...busy,
  service: { ...busy.service, on: false, sending: false, changed_by: "acct_owner01", changed_at: "2026-12-23T12:30:00Z" },
  debug: null,
};

export const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud", 403);
export const notYet = new ApiError("not_available", "The Service pages are not available on this hub yet.", "/", 404);
export const tooLong = new ApiError("too_long", "This level lasts at most 1440 minutes. Nothing was changed.", "/cloud/service/diagnostics", 400);
