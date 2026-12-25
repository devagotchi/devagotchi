// The states of Cloud Admin › Customers › Staff: reading the staff, refused, or shown with a change
// running, a link just made, what the last change did, or why it was refused.

import type { ApiError } from "../../../../../api/call.ts";
import type { StaffAnswer } from "../../../../../api/generated/authz.ts";
import type { RoleLinkMade } from "../../../../../api/generated/tenancy.ts";

export type StaffState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      staff: StaffAnswer;
      /** What a change is doing now: `invite`, `give`, or the `account:role` it takes away. */
      busy?: string;
      /** A role link just made, shown once. */
      made?: RoleLinkMade;
      /** What the last change did. */
      done?: "granted" | "revoked";
      /** Why the last change was not made. */
      error?: ApiError;
    };

/** The end of `day` (`YYYY-MM-DD`, UTC) as Unix seconds: the moment a role given until that day
 * stops. `undefined` for an empty day; `null` for one that is not a day still to come. */
export function untilOf(day: string, now: number): number | undefined | null {
  const text = day.trim();
  if (text === "") return undefined;
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text);
  if (!match) return null;
  const [year, month, date] = [Number(match[1]), Number(match[2]), Number(match[3])];
  const start = Date.UTC(year, month - 1, date);
  const parsed = new Date(start);
  if (parsed.getUTCFullYear() !== year || parsed.getUTCMonth() !== month - 1 || parsed.getUTCDate() !== date) return null;
  const until = start / 1000 + 24 * 60 * 60;
  return until > now ? until : null;
}
