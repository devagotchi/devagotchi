// Installs as the engine answers them (`ops_installs_get`), typed by the generated client: a
// change to the Rust shape stops these from compiling. Made-up numbers and made-up ids.
import type { InstallRow, InstallsAnswer, InstallsDay } from "../../../../../api/generated/ops.ts";

const days: InstallsDay[] = Array.from({ length: 7 }, (_, i) => {
  const main = 3 + i;
  const release = 10 + 2 * i;
  return {
    day: `2026-12-${String(15 + i).padStart(2, "0")}`,
    installs: main + release,
    channels: [
      { item: "release", count: release },
      { item: "main", count: main },
    ],
    platforms: [
      { item: "linux-x86_64", count: release + 1 },
      { item: "macos-aarch64", count: main - 1 },
    ],
    builds: [
      { item: "0.2.0", count: release },
      { item: "main-9e38f47", count: main },
    ],
  };
});

const row = (install: string, i: number): InstallRow => ({
  install,
  first_day: "2026-12-15",
  last_day: `2026-12-${String(21 - (i % 4)).padStart(2, "0")}`,
  reported_days: 7 - (i % 4),
  build: i % 3 === 0 ? "main-9e38f47" : "0.2.0",
  channel: i % 3 === 0 ? "main" : "release",
  edition: i % 5 === 4 ? "hosted" : "self_hosted",
  platform: i % 2 === 0 ? "linux-x86_64" : "macos-aarch64",
  age_days: ["0-1", "2-7", "8-30", "31-90"][i % 4] ?? "8-30",
  machines: 1 + (i % 3),
  boards: i % 4,
  accounts: 1 + (i % 2),
  calls: 40 + i * 13,
  errors: i % 3,
});

const ids = ["3f9a01c2", "b04e77d1", "9c1d2e33", "e5a0f4b8", "71c3d9a0", "0d8e6f12", "a2b4c6d8", "5e7f9a1b", "c0ffee42", "d15ea5e0"];

export const week: InstallsAnswer = {
  receiving: true,
  days: 7,
  installs: 28,
  active_day: 22,
  active_week: 28,
  active_month: 28,
  new: 5,
  machines: 61,
  boards: 34,
  daily: days,
  builds: [
    { item: "0.2.0", count: 19 },
    { item: "main-9e38f47", count: 9 },
  ],
  channels: [
    { item: "release", count: 19 },
    { item: "main", count: 9 },
  ],
  platforms: [
    { item: "linux-x86_64", count: 20 },
    { item: "macos-aarch64", count: 6 },
    { item: "windows-x86_64", count: 2 },
  ],
  editions: [
    { item: "self_hosted", count: 26 },
    { item: "hosted", count: 2 },
  ],
  tools: [
    { tool: "read_file", calls: 4210, failed: 12 },
    { tool: "run", calls: 2950, failed: 140 },
    { tool: "board_prime", calls: 610, failed: 3 },
  ],
  errors: [
    { item: "not_granted", count: 96 },
    { item: "broker_offline", count: 51 },
    { item: "other", count: 8 },
  ],
  rows: ids.map(row),
};

/** A hub that takes no reports: everything empty. */
export const off: InstallsAnswer = {
  receiving: false,
  days: 30,
  installs: 0,
  active_day: 0,
  active_week: 0,
  active_month: 0,
  new: 0,
  machines: 0,
  boards: 0,
  daily: [],
  builds: [],
  channels: [],
  platforms: [],
  editions: [],
  tools: [],
  errors: [],
  rows: [],
};

/** A hub that takes reports, before the first has come. */
export const none: InstallsAnswer = { ...off, receiving: true, daily: days.map((day) => ({ ...day, installs: 0, channels: [], platforms: [], builds: [] })) };
