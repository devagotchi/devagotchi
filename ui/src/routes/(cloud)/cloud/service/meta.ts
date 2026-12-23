// Cloud Admin, Service: how the service runs, from the hub's own measurements (ops/observe):
// Health (requests, errors and latency per route and tool, the objectives and their error budgets,
// the store, outside calls, the processes), Errors (by code over time, newest first, a search by
// request id), A request (one request's trace as a waterfall and its log lines) and Diagnostics
// (the diagnostic levels, who turned each on and when it ends). Behind the release flag
// `observe.screens` until the operator has looked at it: off, the section is not in the menu.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Service",
  order: 50,
  icon: "pulse",
  access: "service:read",
  flag: "observe.screens",
  pages: {
    health: { label: "Health", order: 1 },
    errors: { label: "Errors", order: 2 },
    request: { label: "A request", order: 3 },
    diagnostics: { label: "Diagnostics", order: 4 },
  },
} satisfies SectionMeta;
