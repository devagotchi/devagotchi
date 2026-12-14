// Insights as the engine answers them (`ops_insights_get`), typed by the generated client: a
// change to the Rust shape stops these from compiling. Made-up numbers.
import type { InsightsAnswer } from "../../../../../api/generated/ops.ts";

export const week: InsightsAnswer = {
  on: true,
  days: 7,
  retention_days: 30,
  daily: [
    { day: "2026-12-07", views: 40, visitors: 12 },
    { day: "2026-12-08", views: 55, visitors: 18 },
    { day: "2026-12-09", views: 31, visitors: 9 },
    { day: "2026-12-10", views: 80, visitors: 26 },
    { day: "2026-12-11", views: 120, visitors: 41 },
    { day: "2026-12-12", views: 95, visitors: 33 },
    { day: "2026-12-13", views: 60, visitors: 21 },
  ],
  pages: [
    { item: "/", views: 210, visitors: 90 },
    { item: "/docs", views: 120, visitors: 44 },
    { item: "/connect", views: 61, visitors: 30 },
  ],
  referrers: [{ item: "github.com", views: 40, visitors: 22 }],
  campaigns: [{ item: "newsletter|email|launch", views: 25, visitors: 14 }],
  devices: [
    { item: "Computer", views: 300, visitors: 120 },
    { item: "Phone", views: 81, visitors: 40 },
  ],
  funnel: { visitors: 160, made: 24, secured: 18, admitted: 15, machine: 9, operation: 7 },
  clients: [
    { item: "Claude", count: 14 },
    { item: "ChatGPT", count: 6 },
    { item: "Grok", count: 4 },
  ],
  sign_ins: [
    { item: "google", count: 12 },
    { item: "password", count: 6 },
  ],
  waiting: 3,
  active_week: 7,
  active_month: 11,
};

export const off: InsightsAnswer = {
  ...week,
  on: false,
  retention_days: 0,
  daily: [],
  pages: [],
  referrers: [],
  campaigns: [],
  devices: [],
  funnel: { visitors: 0, made: 0, secured: 0, admitted: 0, machine: 0, operation: 0 },
  clients: [],
  sign_ins: [],
  waiting: 0,
  active_week: 0,
  active_month: 0,
};
