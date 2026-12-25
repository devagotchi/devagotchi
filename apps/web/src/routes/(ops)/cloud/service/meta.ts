// Cloud Admin, Service: how the service runs, from the hub's own measurements (ops/observe):
// Health (requests, errors and latency per route and tool, the objectives and their error budgets,
// the store, outside calls, the processes), Modules (each part of the service, how it is, and the
// switch that turns it off), Errors (by code over time, newest first, a search by
// request id), A request (one request's trace as a waterfall and its log lines) and Diagnostics
// (the diagnostic levels, who turned each on and when it ends). For staff by their permission from
// the first minute: its release flag was retired on 2026-12-25 (the operator's plan, phase 1).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Service",
  order: 50,
  icon: "pulse",
  access: "service:read",
  pages: {
    health: { label: "Health", order: 1 },
    modules: { label: "Modules", order: 2 },
    errors: { label: "Errors", order: 3 },
    request: { label: "A request", order: 4 },
    diagnostics: { label: "Diagnostics", order: 5 },
  },
} satisfies SectionMeta;
