// Activity as the engine answers it (`ops_insights_get`), typed by the generated client: a change to
// the Rust shape stops these from compiling. Made-up numbers, each count as the engine's display
// rules leave it (ADR 0027 point 5).
import type { Count, InsightsAnswer, InsightsCalls, InsightsTenant } from "../../../../../api/generated/ops.ts";

const days = ["2026-12-07", "2026-12-08", "2026-12-09", "2026-12-10", "2026-12-11", "2026-12-12", "2026-12-13"];

const calls = (tenants: Count, all: Count, failures: Count, ms: Count): InsightsCalls => ({ tenants, calls: all, failures, ms });

const names = ["amber-otter", "brisk-heron", "calm-lynx", "deft-wren", "eager-moth", "fond-ibis", "glad-koala", "hazy-finch", "idle-newt", "jolly-crane", "keen-mink", "lucid-vole"];
const tenants: InsightsTenant[] = names.map((name, at) => {
  const all = [1840, 960, 410, 220, 95, 0, 0, 0, 0, 0, 0, 0][at] ?? 0;
  return {
    tenant: `t-${name}`,
    plan: at < 5 ? "pro" : "free",
    calls: all,
    failures: Math.round(all / 60),
    ms: all * 220,
    top_tools: all === 0 ? [] : ["read_file", "run_command", "screenshot"].slice(0, 1 + (at % 3)),
    last_day: all === 0 ? null : days[6 - (at % 4)]!,
  };
});

export const week: InsightsAnswer = {
  on: true,
  days: 7,
  ranges: [7, 30, 90],
  since: "2026-12-07",
  retention_days: 90,
  smallest: 5,
  visits: {
    visitors: 160,
    views: 481,
    daily: [12, 18, 9, 26, 41, 33, 21].map((visitors, at) => ({ day: days[at]!, visitors, views: visitors * 3 })),
    pages: [
      { item: "/", views: 210, visitors: 90 },
      { item: "/docs", views: 120, visitors: 44 },
      { item: "/pricing", views: 88, visitors: 37 },
      { item: "/connect", views: 61, visitors: 30 },
    ],
    referrers: [{ item: "github.com", views: 40, visitors: 22 }],
    campaigns: [{ item: "newsletter|email|launch", views: 25, visitors: 14 }],
    devices: [
      { item: "computer", views: 380, visitors: 120 },
      { item: "phone", views: 101, visitors: 40 },
    ],
  },
  sign_ups: {
    steps: [
      { step: "made", count: 40 },
      { step: "secured", count: 30 },
      { step: "waiting", count: 0 },
      { step: "admitted", count: 25 },
      { step: "machine", count: 15 },
      { step: "operation", count: 11 },
      { step: "board", count: 6 },
    ],
    daily: [5, 0, 6, 5, 7, 8, 9].map((count, at) => ({ day: days[at]!, count })),
    clients: [
      { item: "claude", count: 24 },
      { item: "chatgpt", count: 16 },
    ],
    sign_ins: [
      { item: "google", count: 20 },
      { item: "passkey", count: 10 },
    ],
    waiting: 0,
    active_week: 9,
    active_month: 14,
  },
  usage: {
    metered: true,
    total: calls(12, 3525, 49, 749_700),
    daily: [310, 420, 380, 560, 700, 655, 500].map((all, at) => ({ day: days[at]!, calls: calls(5 + at, all, Math.round(all / 70), all * 210) })),
    plans: [
      { item: "pro", calls: calls(5, 2800, 43, 645_500) },
      { item: "free", calls: calls(7, 725, 6, 104_200) },
    ],
    tools: [
      { item: "read_file", calls: calls(12, 1900, 8, 280_000) },
      { item: "run_command", calls: calls(9, 1210, 37, 390_200) },
      { item: "screenshot", calls: calls(6, 415, 4, 79_500) },
    ],
    tenants,
  },
};

/** A young service: most groups are fewer than five, and counts beside them are not shown. */
export const suppressed: InsightsAnswer = {
  ...week,
  visits: {
    ...week.visits,
    visitors: 41,
    views: 130,
    daily: week.visits.daily.map((day, at) => (at === 2 ? { ...day, visitors: "fewer", views: "fewer" } : at === 6 ? { ...day, visitors: "inferable", views: "inferable" } : day)),
    pages: [
      { item: "/", views: 70, visitors: 30 },
      { item: "/docs", views: "inferable", visitors: "inferable" },
      { item: "/pricing", views: "fewer", visitors: "fewer" },
    ],
    referrers: [{ item: "github.com", views: "fewer", visitors: "fewer" }],
    campaigns: [],
    devices: [
      { item: "computer", views: "inferable", visitors: "inferable" },
      { item: "phone", views: "fewer", visitors: "fewer" },
    ],
  },
  sign_ups: {
    ...week.sign_ups,
    steps: [
      { step: "made", count: 9 },
      { step: "secured", count: 6 },
      { step: "waiting", count: "fewer" },
      { step: "admitted", count: 5 },
      { step: "machine", count: "fewer" },
      { step: "operation", count: "fewer" },
      { step: "board", count: 0 },
    ],
    daily: [0, 0, 2, 0, 5, 1, 1].map((count, at) => ({ day: days[at]!, count: count === 0 ? 0 : at === 4 ? ("inferable" as const) : ("fewer" as const) })),
    clients: [
      { item: "chatgpt", count: "fewer" },
      { item: "claude", count: "inferable" },
    ],
    sign_ins: [{ item: "passkey", count: 6 }],
    waiting: "fewer",
    active_week: "fewer",
    active_month: 6,
  },
  usage: {
    ...week.usage,
    total: calls(6, 1300, 18, 260_000),
    plans: [
      { item: "free", calls: calls("fewer", "fewer", "fewer", "fewer") },
      { item: "pro", calls: calls("fewer", "fewer", "fewer", "fewer") },
    ],
    tools: [
      { item: "read_file", calls: calls(6, 900, 6, 150_000) },
      { item: "run_command", calls: calls("inferable", "inferable", "inferable", "inferable") },
      { item: "screenshot", calls: calls("fewer", "fewer", "fewer", "fewer") },
    ],
  },
};

/** Read by a role that reads the measurements and not the customers. */
export const noCustomers: InsightsAnswer = { ...week, usage: { ...week.usage, tenants: null } };

/** A hub that keeps no measurements. */
export const off: InsightsAnswer = {
  ...week,
  on: false,
  retention_days: 0,
  visits: { visitors: 0, views: 0, daily: week.visits.daily.map((day) => ({ ...day, visitors: 0, views: 0 })), pages: [], referrers: [], campaigns: [], devices: [] },
  sign_ups: { steps: week.sign_ups.steps.map((step) => ({ ...step, count: 0 })), daily: [], clients: [], sign_ins: [], waiting: 0, active_week: 0, active_month: 0 },
  usage: { metered: false, total: calls(0, 0, 0, 0), daily: [], plans: [], tools: [], tenants: null },
};

/** A hub that counts, before anything has been counted in the range. */
export const quiet: InsightsAnswer = {
  ...off,
  on: true,
  retention_days: 90,
  usage: { ...off.usage, metered: true, daily: week.usage.daily.map((day) => ({ ...day, calls: calls(0, 0, 0, 0) })), tenants: [] },
  sign_ups: { ...off.sign_ups, daily: week.sign_ups.daily.map((day) => ({ ...day, count: 0 })) },
};
