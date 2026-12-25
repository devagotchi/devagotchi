// The claim page's states (ADR 0020): reading where the claim stands, the code and the built-in
// account's password, the operator's own sign-in (what staff need, no customer field: ADR 0020,
// amended 2026-12-25), done. Where each step stands is the engine's (`identity_claim_get`); these
// are the page's around it.

import type { ApiError } from "../../../api/call.ts";
import type { ClaimAnswer, ClaimMail, FieldAsks, OperatorIn } from "../../../api/generated/identity.ts";

export type ClaimView =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  /** Nobody has claimed it: the code (from the link, or typed) and the built-in password. */
  | { kind: "open"; answer: ClaimAnswer; code: string }
  /** Signed in as the built-in account: the person's own account comes next. */
  | { kind: "master"; answer: ClaimAnswer }
  /** The operator's account is made: on to Cloud Admin's setup guide. */
  | { kind: "made"; next: string }
  /** It is claimed already, or never claimed in a browser: sign in. */
  | { kind: "done"; answer: ClaimAnswer }
  | { kind: "not_here"; answer: ClaimAnswer };

/** The operator as the second step's form holds them: what `identity_master_make` takes. */
export type OperatorChoice = OperatorIn;

export const blankOperator = (): OperatorChoice => ({
  username: "",
  email: "",
  first_name: "",
  last_name: "",
  password: "",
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
export function fieldOf(code: string): keyof OperatorChoice | "code" | undefined {
  if (code.startsWith("username_") || code === "invalid_username") return "username";
  if (code === "invalid_email" || code === "email_taken") return "email";
  if (code === "invalid_name") return "first_name";
  if (code.startsWith("password_")) return "password";
  if (code === "wrong_code") return "code";
  return undefined;
}

/** Whether every field staff are required to give is filled (`fields`, the operator's sign-up fields
 * for staff): the hub checks each one again. */
export function filled(person: OperatorChoice, fields: FieldAsks): boolean {
  const needed = [person.username, person.email, person.password];
  if (fields.first_name === "required") needed.push(person.first_name ?? "");
  if (fields.last_name === "required") needed.push(person.last_name ?? "");
  return needed.every((value) => value.trim() !== "");
}

/** The operator as the engine takes them: a name staff are not asked left empty. */
export const operatorOf = (person: OperatorChoice, fields: FieldAsks): OperatorIn => ({
  ...person,
  first_name: fields.first_name === "not_asked" ? "" : person.first_name,
  last_name: fields.last_name === "not_asked" ? "" : person.last_name,
});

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
