// Cloud Admin › Customers › A customer (POA&M 51 and 77): no customer chosen yet, reading one,
// refused, or shown with a change running, refused, or just made (a welcome sent again, its link
// shown this once). Everything shown is the engine's (`tenancy_customer_get`, with what the space
// used from `tenancy_usage_get` when the viewer may read usage); these are the rules for showing it.

import type { ApiError } from "../../../../../api/call.ts";
import type { CustomerAnswer, CustomerEvent, PlanSet, TenantUsage, WelcomeSent } from "../../../../../api/generated/tenancy.ts";

/** What a change is doing now: the plan, the space's suspension, the welcome, a note added, or
 * one note deleted (by its id). */
export type Busy = "plan" | "suspend" | "resume" | "welcome" | "note" | `delete:${string}`;

export type CustomerState =
  | { kind: "asking" }
  | { kind: "loading"; tenant: string }
  | { kind: "refused"; tenant: string; error: ApiError }
  | {
      kind: "shown";
      answer: CustomerAnswer;
      /** What the space used over the last days, when the viewer may read usage. */
      usage?: TenantUsage;
      busy?: Busy;
      /** Why the last change was not made, and which. */
      error?: ApiError;
      /** A welcome just sent again: its link, shown this once. */
      sent?: WelcomeSent;
    };

/** The changes a page makes, each as the engine takes it. */
export interface CustomerChanges {
  onplan?: (change: PlanSet) => void;
  onsuspend?: (reason: string) => void;
  onresume?: () => void;
  onwelcome?: (days: number) => void;
  onnote?: (text: string) => void;
  ondelete?: (note: string) => void;
}

/** The name a customer goes by on their page: their name, their username, their email, or their
 * space's id when their account says none of them yet. */
export function nameOf(answer: CustomerAnswer, username: (name: string) => string): string {
  const row = answer.customer;
  return row.name ?? (row.username ? username(row.username) : undefined) ?? row.email ?? row.tenant;
}

/** How a customer can sign in now, by what their account holds: a password, a passkey or a
 * sign-in provider; a welcome link not used yet (until when); a welcome link that lapsed unused;
 * or nothing, an account an AI app made that nobody secured. */
export type SignIn =
  | { kind: "password" }
  | { kind: "passkey" }
  | { kind: "provider"; providers: string[] }
  | { kind: "welcome"; until: number }
  | { kind: "lapsed" }
  | { kind: "unsecured" };

/** The sign-ins of a provider (Google, GitHub), not the email address a password is kept under. */
export const providersOf = (answer: CustomerAnswer) => answer.customer.sign_ins.filter((each) => !each.startsWith("email"));

export function signInOf(answer: CustomerAnswer): SignIn {
  if (answer.password) return { kind: "password" };
  if (answer.passkeys > 0) return { kind: "passkey" };
  const providers = providersOf(answer);
  if (providers.length > 0) return { kind: "provider", providers };
  if (answer.welcome_until != null) return { kind: "welcome", until: answer.welcome_until };
  if (answer.added_directly) return { kind: "lapsed" };
  return { kind: "unsecured" };
}

/** Whether staff may send this customer's welcome again: added directly, no password chosen yet,
 * their space running. The engine decides again when it is sent. */
export const welcomeOffered = (answer: CustomerAnswer) =>
  answer.can_change && answer.added_directly && !answer.password && answer.customer.suspended_at == null;

/** What a step on the chain was, for its tone on a time line: suspended, a warning; resumed or let
 * in, done; anything else, a plain fact. */
export function toneOf(event: CustomerEvent): "neutral" | "success" | "warning" | "pending" {
  if (event.event === "tenant.suspended") return "warning";
  if (event.event === "tenant.resumed" || event.event === "tenant.admitted") return "success";
  if (event.event === "tenant.waiting") return "pending";
  return "neutral";
}

/** The customer the page's address names (`?tenant=`, as `customerHref` writes it), if any. */
export const tenantFrom = (search: string) => new URLSearchParams(search).get("tenant")?.trim() || undefined;

/** Unix seconds as `YYYY-MM-DD`, as the plan dialog takes an end. */
export const day = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 10);
