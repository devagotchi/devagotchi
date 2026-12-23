// Activity's state: reading, refused, or shown with the engine's answer; and a count as the page
// draws it. Every count is the engine's, already held to the display rules (ADR 0027 point 5): a
// withheld one is never a number here, so nothing on this page decides what may be shown.
import type { ApiError } from "../../../../../api/call.ts";
import type { Count, InsightsAnswer } from "../../../../../api/generated/ops.ts";
import { content as t } from "./content.ts";

export type InsightsState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: InsightsAnswer };

/** Whether the engine showed `count`. */
export const shown = (count: Count): count is number => typeof count === "number";

/** `count` for a chart: its number, or a gap. */
export const point = (count: Count): number | null => (shown(count) ? count : null);

/** `count` for a bar: its number, or nothing drawn (its words say why). */
export const bar = (count: Count): number => (shown(count) ? count : 0);

/** `count` in words: the number, or why it is not shown. */
export function text(count: Count, smallest: number, format: (n: number) => string = (n) => n.toLocaleString()): string {
  if (shown(count)) return format(count);
  return count === "fewer" ? t.withheld.fewer(smallest) : t.withheld.inferable;
}

/** Milliseconds in words. */
export function duration(ms: number): string {
  if (ms < 1000) return `${Math.round(ms)} ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(1)} s`;
  if (ms < 3_600_000) return `${Math.round(ms / 60_000)} min`;
  const hours = Math.floor(ms / 3_600_000);
  return `${hours} h ${Math.round((ms % 3_600_000) / 60_000)} min`;
}

/** How many counts of `answer` the engine withheld. */
export function withheldIn(answer: InsightsAnswer): number {
  let n = 0;
  const walk = (value: unknown): void => {
    if (value === "fewer" || value === "inferable") n += 1;
    else if (Array.isArray(value)) value.forEach(walk);
    else if (value !== null && typeof value === "object") Object.values(value).forEach(walk);
  };
  walk({ visits: answer.visits, sign_ups: answer.sign_ups, usage: { ...answer.usage, tenants: null } });
  return n;
}
