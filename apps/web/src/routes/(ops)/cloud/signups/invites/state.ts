// Cloud Admin › Sign-ups › Invites: reading the invites, refused, or shown with what was read; a
// change busy, refused, or just made (its code shown this once); and what an invite would say,
// previewed before it is made. The invites, their states, the plans one may give, every word an
// invite says to its person and the friendly address its space gets (POA&M 322) are the engine's
// (`tenancy_invites_list`, `tenancy_invite_make`, `tenancy_invite_preview`, `tenancy_invite_revoke`,
// `tenancy_invite_address`).

import type { ApiError } from "../../../../../api/call.ts";
import type {
  InviteAddressIn,
  InviteMade,
  InviteMake,
  InviteMessage,
  InvitesAnswer,
  OfferDuration,
  OfferIn,
} from "../../../../../api/generated/tenancy.ts";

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
  /** The friendly address for their space, a label on the hub's names: the engine's proposal
   * until staff type their own; empty for none (a random address, as every space has). */
  address: string;
  /** Whether staff typed the address themselves, so the engine's proposal no longer replaces it. */
  addressTyped: boolean;
}

/** Whether the form offers a friendly address: `offered`; `not_in_plan` when the plan gives a random
 * address only; `many` when the invite is a code for many (an address is one space's); `none` when
 * the hub gives spaces no addresses. Each part is the engine's answer: its names, its plans. */
export type AddressOffer = "offered" | "not_in_plan" | "many" | "none";

export function addressOffer(invites: InvitesAnswer, choice: InviteChoice): AddressOffer {
  if (!invites.address_suffix) return "none";
  if (choice.email.trim() === "" && choice.uses !== "one") return "many";
  const plan = choice.plan ? invites.plans.find((one) => one.id === choice.plan) : invites.plans.find((one) => one.default);
  return plan && !plan.address ? "not_in_plan" : "offered";
}

/** What the form asks the engine about the address: the label staff typed, or with none, a
 * proposal from who it is for and their email, on the plan chosen. */
export const askOf = (choice: InviteChoice): InviteAddressIn => ({
  label: choice.addressTyped ? choice.address.trim() : "",
  name: choice.label.trim(),
  email: choice.email.trim(),
  plan: choice.plan || null,
});

/** A label as the engine keeps it: trimmed and lowercase. */
export const keptLabel = (typed: string) => typed.trim().toLowerCase();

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
  address: "",
  addressTyped: false,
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

/** The form as the engine takes it: an invite to one person is used once; its friendly address
 * only where the form offers one (the form clears it otherwise). */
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
    address: keptLabel(choice.address) || null,
  };
}

/** A time in seconds as a day, in the reader's own calendar. */
export const day = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 10);
