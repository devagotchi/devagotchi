// Cloud Admin › Sign-ups › Invites: reading the invites, refused, or shown with what was read; a
// change busy, refused, or just made (its code shown this once); and what an invite would say,
// previewed before it is made. The invites, their states, the plans one may give and every word an
// invite says to its person are the engine's (`tenancy_invites_list`, `tenancy_invite_make`,
// `tenancy_invite_preview`, `tenancy_invite_revoke`).

import type { ApiError } from "../../../../../api/call.ts";
import type { InviteMade, InviteMake, InviteMessage, InvitesAnswer, OfferDuration, OfferIn } from "../../../../../api/generated/tenancy.ts";

export type InvitesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; invites: InvitesAnswer; busy?: string; error?: ApiError; made?: InviteMade; preview?: InviteMessage };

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
  /** The one person it is for; empty: a code for anyone who has it. */
  email: string;
  /** The team's note, the site's to start with. */
  note: string;
  /** The offers, as typed, each a coupon's terms: a percentage off, for how long. */
  offers: OfferChoice[];
}

/** One offer as the form holds it. */
export interface OfferChoice {
  percent: number | null;
  duration: OfferDuration;
  months: number | null;
}

/** The most offers an invite carries (the engine's `OFFERS_MAX`). */
export const OFFERS_MAX = 3;

export const blankOffer = (): OfferChoice => ({ percent: null, duration: "repeating", months: null });

export const blankInvite = (note = ""): InviteChoice => ({
  label: "",
  uses: "one",
  days: "7",
  plan: "",
  early: false,
  cohort: "early-adopters",
  ends: "",
  email: "",
  note,
  offers: [],
});

/** A number as typed, or `null` when the field is empty (a number field gives `null` or `""`). */
const count = (typed: number | string | null): number | null => (typed === null || typed === "" ? null : Number(typed));

/** The offers as the engine takes them: each with a percentage, months only for a repeating one. */
export function offersOf(choice: InviteChoice): OfferIn[] {
  return choice.offers.flatMap((offer) => {
    const percent = count(offer.percent);
    if (percent === null) return [];
    return [{ percent_off: percent, duration: offer.duration, months: offer.duration === "repeating" ? count(offer.months) : null }];
  });
}

/** The form as the engine takes it: an invite to one person is used once. */
export function makeOf(choice: InviteChoice): InviteMake {
  const email = choice.email.trim();
  return {
    label: choice.label.trim(),
    uses: email || choice.uses === "one" ? 1 : null,
    days: Number(choice.days),
    plan: choice.plan || null,
    grant: choice.early ? { cohort: choice.cohort.trim(), ends: choice.ends } : null,
    email: email || null,
    note: choice.note,
    offers: offersOf(choice),
  };
}

/** A time in seconds as a day, in the reader's own calendar. */
export const day = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 10);
