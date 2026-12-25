// Cloud Admin › Customers › Add a customer (POA&M 325): reading what the form offers, refused, or
// shown; adding busy, refused, or just done (their welcome link shown this once). The plans, the
// team's note, whether the hub sends mail, the link's days, the friendly address and every word
// the welcome says are the engine's (`tenancy_customer_form`, `tenancy_customer_make`,
// `tenancy_invite_address`).

import type { ApiError } from "../../../../../api/call.ts";
import type { CustomerForm, CustomerMade, CustomerMake, FieldAsks, InviteAddressIn, OfferDuration, OfferIn } from "../../../../../api/generated/tenancy.ts";

export type AddState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; form: CustomerForm; busy?: boolean; error?: ApiError; made?: CustomerMade };

/** One offer as the form holds it. */
export interface OfferChoice {
  percent: number | null;
  duration: OfferDuration;
  months: number | null;
}

/** The customer as the form holds them. */
export interface CustomerChoice {
  first: string;
  last: string;
  email: string;
  /** A plan id, or empty for the default plan. */
  plan: string;
  early: boolean;
  cohort: string;
  /** `YYYY-MM-DD`, or empty: the grant does not end. */
  ends: string;
  /** The team's note, the site's to start with. */
  note: string;
  offers: OfferChoice[];
  /** The friendly address for their space: the engine's proposal until staff type their own. */
  address: string;
  addressTyped: boolean;
  /** How many days their welcome link works, one of the engine's. */
  days: string;
}

/** The most offers a customer is given (the engine's `OFFERS_MAX`). */
export const OFFERS_MAX = 3;

export const blankOffer = (): OfferChoice => ({ percent: null, duration: "repeating", months: null });

/** A new customer, the site's note and the engine's default days to start with. */
export const blankCustomer = (form?: CustomerForm): CustomerChoice => ({
  first: "",
  last: "",
  email: "",
  plan: "",
  early: false,
  cohort: "early-adopters",
  ends: "",
  note: form?.note ?? "",
  offers: [],
  address: "",
  addressTyped: false,
  days: String(form?.days_default ?? 7),
});

/** What a customer on the plan chosen is asked (identity's sign-up fields, POA&M 325): the plan's,
 * or the default plan's when none is chosen. */
export function fieldsOf(form: CustomerForm, choice: CustomerChoice): FieldAsks {
  if (!choice.plan) return form.fields;
  return form.plan_fields.find((one) => one.plan === choice.plan)?.fields ?? form.fields;
}

/** Whether all the form needs is there: their email, and each name their plan's customers are
 * required to give. */
export function complete(choice: CustomerChoice, fields: FieldAsks): boolean {
  const needed = [choice.email];
  if (fields.first_name === "required") needed.push(choice.first);
  if (fields.last_name === "required") needed.push(choice.last);
  return needed.every((typed) => typed.trim() !== "");
}

/** The choice with a name their plan's customers are not asked left empty. */
export const askedOf = (choice: CustomerChoice, fields: FieldAsks): CustomerChoice => ({
  ...choice,
  first: fields.first_name === "not_asked" ? "" : choice.first,
  last: fields.last_name === "not_asked" ? "" : choice.last,
});

/** Whether the form offers a friendly address: `offered`; `not_in_plan` when the plan gives a random
 * address only; `none` when the hub gives spaces no addresses. Each part is the engine's answer. */
export type AddressOffer = "offered" | "not_in_plan" | "none";

export function addressOffer(form: CustomerForm, choice: CustomerChoice): AddressOffer {
  if (!form.address_suffix) return "none";
  const plan = choice.plan ? form.plans.find((one) => one.id === choice.plan) : form.plans.find((one) => one.default);
  return plan && !plan.address ? "not_in_plan" : "offered";
}

/** What the form asks the engine about the address: the label staff typed, or with none, a proposal
 * from their name and email, on the plan chosen. */
export const askOf = (choice: CustomerChoice): InviteAddressIn => ({
  label: choice.addressTyped ? choice.address.trim() : "",
  name: `${choice.first.trim()} ${choice.last.trim()}`.trim(),
  email: choice.email.trim(),
  plan: choice.plan || null,
});

/** A label as the engine keeps it: trimmed and lowercase. */
export const keptLabel = (typed: string) => typed.trim().toLowerCase();

/** A number as typed, or `null` when the field is empty (a number field gives `null` or `""`). */
const count = (typed: number | string | null): number | null => (typed === null || typed === "" ? null : Number(typed));

/** The offers as the engine takes them: each with a percentage, months only for a repeating one. */
export function offersOf(choice: CustomerChoice): OfferIn[] {
  return choice.offers.flatMap((offer) => {
    const percent = count(offer.percent);
    if (percent === null) return [];
    return [{ percent_off: percent, duration: offer.duration, months: offer.duration === "repeating" ? count(offer.months) : null }];
  });
}

/** The form as the engine takes it; its friendly address only where the form offers one. */
export function makeOf(choice: CustomerChoice, offered: AddressOffer): CustomerMake {
  return {
    email: choice.email.trim(),
    first_name: choice.first.trim(),
    last_name: choice.last.trim(),
    plan: choice.plan || null,
    grant: choice.early ? { cohort: choice.cohort.trim(), ends: choice.ends } : null,
    note: choice.note,
    offers: offersOf(choice),
    address: offered === "offered" ? keptLabel(choice.address) || null : null,
    days: Number(choice.days),
  };
}

/** A time in seconds as a day. */
export const day = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 10);
