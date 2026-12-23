// The answers Service › Health's stories and tests show, typed against the generated observe types:
// a change to the Rust shape stops these from compiling. Shaped as
// `engine/hub/src/ops/observe/measure/http.rs` writes them.

import { ApiError } from "../../../../../api/call.ts";
import type { HealthAnswer, HealthPoint, LevelPoint, Objective } from "../../../../../api/generated/observe.ts";

const start = Date.parse("2026-12-23T09:00:00Z");
const at = (index: number, step: number) => new Date(start + index * step * 1000).toISOString().replace(".000Z", "Z");

/** A day of fifteen-minute steps: busier in the afternoon, a burst of failures at three. */
function day(): HealthPoint[] {
  return Array.from({ length: 96 }, (_, index) => {
    const busy = Math.round(40 + 30 * Math.sin((index / 96) * Math.PI) + (index % 7) * 3);
    const errors = index === 60 || index === 61 ? 9 : index % 23 === 0 ? 1 : 0;
    return {
      at: at(index, 900),
      requests: busy,
      errors,
      refused: index % 5 === 0 ? 3 : 1,
      p50_ms: 18 + (index % 4),
      p95_ms: index === 60 ? 820 : 140 + (index % 9) * 12,
      tool_calls: Math.round(busy / 3),
      tool_errors: index % 31 === 0 ? 1 : 0,
    };
  });
}

const levels = (base: number, wobble: number): LevelPoint[] => Array.from({ length: 96 }, (_, index) => ({ at: at(index, 900), value: base + (index % 12) * wobble }));

const objective = (fields: Partial<Objective> & Pick<Objective, "id" | "name" | "good_is">): Objective => ({
  target: 0.99,
  days: 28,
  good: 0,
  total: 0,
  achieved: null,
  budget_left: null,
  burn_hour: null,
  state: "too_few",
  note: "",
  ...fields,
});

export const objectives: Objective[] = [
  objective({ id: "hub_tools", name: "AI tool calls the hub answers itself", good_is: "answered within 300 ms", good: 18_311, total: 18_420, achieved: 0.9941, budget_left: 0.4082, burn_hour: 0.62, state: "met", note: "Every MCP tool call that does not go to a machine." }),
  objective({ id: "machine_tools", name: "AI tool calls through a machine", good_is: "within the machine's budget plus 150 ms", state: "not_measured", note: "Not measured yet: the machine's own time is not yet split from the hub's (platform-foundations T2)." }),
  objective({ id: "reads", name: "Pages and API reads", good_is: "answered within 500 ms", good: 61_204, total: 61_920, achieved: 0.9884, budget_left: -0.1564, burn_hour: 2.4, state: "missed", note: "Every GET but the MCP endpoint, sign-in and the health probe." }),
  objective({ id: "sign_in_answered", name: "Sign-in and the token endpoint", good_is: "answered without a server error", target: 0.999, good: 4_810, total: 4_812, achieved: 0.9996, budget_left: 0.5844, burn_hour: 0, state: "met", note: "The sign-in pages, passkeys, provider callbacks and the OAuth token endpoint." }),
  objective({ id: "sign_in_fast", name: "Sign-in and the token endpoint", good_is: "answered within 1 s", good: 4_771, total: 4_812, achieved: 0.9915, budget_left: 0.148, burn_hour: 1.1, state: "at_risk", note: "The same requests, by how long they took." }),
  objective({ id: "available", name: "The MCP endpoint and sign-in", good_is: "available (no server error)", target: 0.999, good: 23_170, total: 23_232, achieved: 0.9973, budget_left: -1.6687, burn_hour: 8.3, state: "missed", note: "Every request to /mcp and the sign-in routes." }),
];

const timeline = day();
const total = timeline.reduce((sum, point) => sum + point.requests, 0);

/** A busy day on a Linux hub. */
export const busy: HealthAnswer = {
  hours: 24,
  step_seconds: 900,
  since: at(0, 900),
  now: at(95, 900),
  requests: {
    requests: total,
    per_minute: Math.round((total / 1440) * 100) / 100,
    errors: timeline.reduce((sum, point) => sum + point.errors, 0),
    refused: timeline.reduce((sum, point) => sum + point.refused, 0),
    p50_ms: 19.2,
    p95_ms: 188.4,
    p99_ms: 612.0,
  },
  timeline,
  routes: [
    { route: "/mcp", method: "POST", traffic: { requests: 1620, per_minute: 1.13, errors: 14, refused: 2, p50_ms: 31.4, p95_ms: 240.7, p99_ms: 880.2 } },
    { route: "/api/v1/events", method: "GET", traffic: { requests: 980, per_minute: 0.68, errors: 0, refused: 0, p50_ms: 3.1, p95_ms: 9.8, p99_ms: 22.4 } },
    { route: "/api/v1/identity/session", method: "GET", traffic: { requests: 860, per_minute: 0.6, errors: 0, refused: 12, p50_ms: 4.0, p95_ms: 11.2, p99_ms: 30.0 } },
    { route: "/api/v1/machines", method: "GET", traffic: { requests: 410, per_minute: 0.28, errors: 1, refused: 6, p50_ms: 12.7, p95_ms: 96.0, p99_ms: 240.0 } },
    { route: "/auth/login", method: "POST", traffic: { requests: 120, per_minute: 0.08, errors: 0, refused: 9, p50_ms: 210.0, p95_ms: 640.0, p99_ms: 980.0 } },
    { route: "/api/v1/ops/installs", method: "GET", traffic: { requests: 44, per_minute: 0.03, errors: 0, refused: 0, p50_ms: 18.0, p95_ms: 42.0, p99_ms: 60.0 } },
  ],
  tools: [
    { tool: "run", via: "machine", calls: 520, errors: 9, p50_ms: 410.0, p95_ms: 2210.0, p99_ms: 5020.0 },
    { tool: "read_file", via: "machine", calls: 380, errors: 1, p50_ms: 62.0, p95_ms: 240.0, p99_ms: 410.0 },
    { tool: "whoami", via: "hub", calls: 140, errors: 0, p50_ms: 2.4, p95_ms: 6.1, p99_ms: 9.8 },
    { tool: "board_ticket_get", via: "hub", calls: 96, errors: 0, p50_ms: 11.0, p95_ms: 38.0, p99_ms: 61.0 },
  ],
  objectives,
  database: {
    queries: 48_210,
    p50_ms: 0.9,
    p95_ms: 6.4,
    p99_ms: 21.0,
    tables: [
      { table: "audit_entries", operation: "INSERT", queries: 2210, p95_ms: 9.1, total_ms: 9_820.0 },
      { table: "auth_sessions", operation: "SELECT", queries: 9_610, p95_ms: 1.8, total_ms: 6_402.4 },
      { table: "observe_minutes", operation: "INSERT", queries: 1440, p95_ms: 4.2, total_ms: 3_110.0 },
      { table: "machines_devices", operation: "SELECT", queries: 3_020, p95_ms: 2.2, total_ms: 2_200.5 },
    ],
    pool_used: 3,
    pool_idle: 7,
    wait_p95_ms: 0.4,
    retried: 6,
    gave_up: 0,
  },
  outside: [
    { host: "api.cloudflare.com", calls: 24, errors: 1, p50_ms: 140.0, p95_ms: 610.0 },
    { host: "api.postmarkapp.com", calls: 9, errors: 0, p50_ms: 210.0, p95_ms: 330.0 },
  ],
  process: {
    processes: 1,
    platform: true,
    memory_bytes: 182_452_224,
    cpu_percent: 6.4,
    open_files: 84,
    threads: 22,
    tasks: 61,
    memory: levels(170 * 1024 * 1024, 1.3 * 1024 * 1024),
    cpu: levels(4, 0.4),
  },
  build: "main-f7f77d7",
  channel: "main",
  dropped: { minutes: 0, errors: 0, traces: 0 },
};

/** A hub just started: nothing measured yet. */
export const fresh: HealthAnswer = {
  ...busy,
  hours: 1,
  step_seconds: 60,
  since: null,
  requests: { requests: 0, per_minute: 0, errors: 0, refused: 0, p50_ms: null, p95_ms: null, p99_ms: null },
  timeline: [],
  routes: [],
  tools: [],
  objectives: objectives.map((each) => (each.state === "not_measured" ? each : { ...each, good: 0, total: 0, achieved: null, budget_left: null, burn_hour: null, state: "too_few" })),
  database: { queries: 0, p50_ms: null, p95_ms: null, p99_ms: null, tables: [], pool_used: null, pool_idle: null, wait_p95_ms: null, retried: 0, gave_up: 0 },
  outside: [],
  process: { processes: 0, platform: false, memory_bytes: null, cpu_percent: null, open_files: null, threads: null, tasks: null, memory: [], cpu: [] },
};

/** A hub on another platform, where memory and CPU are not read, that lost some minutes. */
export const elsewhere: HealthAnswer = {
  ...busy,
  process: { ...busy.process, platform: false, memory_bytes: null, cpu_percent: null, open_files: null, threads: null, memory: [], cpu: [] },
  dropped: { minutes: 3, errors: 0, traces: 12 },
};

export const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud", 403);
export const notYet = new ApiError("not_available", "The Service pages are not available on this hub yet.", "/", 404);
