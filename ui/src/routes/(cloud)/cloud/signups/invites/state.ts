// Cloud Admin › Sign-ups › Invites: reading the invites, refused, or shown with what was read; a
// change busy, refused, or just made (its code shown this once). The invites, their states and the
// plans one may give are the engine's (`tenancy_invites_list`, `tenancy_invite_make`,
// `tenancy_invite_revoke`).

import type { ApiError } from "../../../../../api/call.ts";
import type { InviteMade, InviteMake, InvitesAnswer } from "../../../../../api/generated/tenancy.ts";

export type InvitesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; invites: InvitesAnswer; busy?: string; error?: ApiError; made?: InviteMade };

/** The new invite as the form holds it. */
export interface InviteChoice {
  label: string;
  /** `one`: a single person; `many`: as many as come until it expires. */
  uses: "one" | "many";
  days: string;
  /** A plan id, or empty for the default plan. */
  plan: string;
  early: boolean;
  cohort: string;
  /** `YYYY-MM-DD`, or empty: the grant does not end. */
  ends: string;
}

export const blankInvite = (): InviteChoice => ({ label: "", uses: "one", days: "7", plan: "", early: false, cohort: "early-adopters", ends: "" });

/** The form as the engine takes it. */
export function makeOf(choice: InviteChoice): InviteMake {
  return {
    label: choice.label.trim(),
    uses: choice.uses === "one" ? 1 : null,
    days: Number(choice.days),
    plan: choice.plan || null,
    grant: choice.early ? { cohort: choice.cohort.trim(), ends: choice.ends } : null,
  };
}

/** A time in seconds as a day, in the reader's own calendar. */
export const day = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 10);
