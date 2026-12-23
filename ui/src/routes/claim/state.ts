// The claim page's states (ADR 0020): reading where the claim stands, the code and the built-in
// account's password, the person's own master account, done. Where each step stands is the
// engine's (`identity_claim_get`); these are the page's around it.

import type { ApiError } from "../../api/call.ts";
import type { AgeAnswer, ClaimAnswer, ClaimMail } from "../../api/generated/identity.ts";

export type ClaimView =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  /** Nobody has claimed it: the code (from the link, or typed) and the built-in password. */
  | { kind: "open"; answer: ClaimAnswer; code: string }
  /** Signed in as the built-in account: the person's own account comes next. */
  | { kind: "master"; answer: ClaimAnswer }
  /** The master account is made: on to the hub. */
  | { kind: "made"; next: string }
  /** It is claimed already, or never claimed in a browser: sign in. */
  | { kind: "done"; answer: ClaimAnswer }
  | { kind: "not_here"; answer: ClaimAnswer };

/** The person as the master-account form holds them. */
export interface PersonChoice {
  username: string;
  email: string;
  first_name: string;
  last_name: string;
  password: string;
  age: AgeAnswer | "";
}

export const blankPerson = (): PersonChoice => ({
  username: "",
  email: "",
  first_name: "",
  last_name: "",
  password: "",
  age: "",
});

/** The code a claim link carries after its `#`, as typed; empty when there is none. */
export function codeOf(hash: string): string {
  return decodeURIComponent(hash.replace(/^#/, "")).trim();
}

/** The view an answer of `identity_claim_get` opens, with `code` from the link. */
export function viewOf(answer: ClaimAnswer, code: string): ClaimView {
  switch (answer.state) {
    case "open":
      return { kind: "open", answer, code };
    case "master":
      return { kind: "master", answer };
    case "not_here":
      return { kind: "not_here", answer };
    default:
      return { kind: "done", answer };
  }
}

/** Which field a refusal belongs to, so it is shown there (ui.md Q7); `undefined`: the form's. */
export function fieldOf(code: string): keyof PersonChoice | "code" | undefined {
  if (code.startsWith("username_") || code === "invalid_username") return "username";
  if (code === "invalid_email" || code === "email_taken") return "email";
  if (code === "invalid_name") return "first_name";
  if (code === "too_young") return "age";
  if (code.startsWith("password_")) return "password";
  if (code === "wrong_code") return "code";
  return undefined;
}

/** Whether every field is filled: the hub checks each one again. */
export const filled = (person: PersonChoice) =>
  [person.username, person.email, person.first_name, person.last_name, person.password].every((value) => value.trim() !== "") &&
  person.age !== "";

/** Asking for a fresh claim link by email (`identity_claim_mail`): not yet, on its way, sent, or refused. */
export type MailAsk =
  | { kind: "idle" }
  | { kind: "sending" }
  | { kind: "sent"; minutes: number }
  | { kind: "refused"; error: ApiError };

/** What the hub lacks to email a fresh claim link (the engine says which, never the address); `undefined` when it can. */
export function mailNeeds(mail: ClaimMail | null | undefined): "owner_email" | "mail" | "both" | undefined {
  if (!mail) return undefined;
  if (!mail.owner_email && !mail.mail) return "both";
  if (!mail.owner_email) return "owner_email";
  if (!mail.mail) return "mail";
  return undefined;
}
