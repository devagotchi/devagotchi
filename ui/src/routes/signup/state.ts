// The sign-up page's states (ADR 0020): reading the sign-up rule, the form (with an invite code
// from the link or typed, and what the engine says it gives), the account made. The rule, the age
// a plan asks for and what an invite gives are the engine's (`identity_sign_up_get`,
// `identity_invite_check`); these are the page's around them.

import type { ApiError } from "../../api/call.ts";
import type { AgeAnswer, InviteCheck, SignUpAnswer, SpaceAddress } from "../../api/generated/identity.ts";

export type SignUpView =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  /** A hub with one owner: nobody signs up, the owner adds people. */
  | { kind: "none"; answer: SignUpAnswer }
  | { kind: "form"; answer: SignUpAnswer; invite: string; check?: InviteCheck }
  /** Made and signed in: let in now, or waiting to be let in; with what became of the friendly
   * address its invite proposed (POA&M 322), which the page stays to say. */
  | { kind: "made"; waiting: boolean; next: string; address?: SpaceAddress | null };

/** The person as the form holds them. */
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

/** The invite code a sign-up link carries after `#invite=`; empty when there is none. */
export function inviteOf(hash: string): string {
  const found = new URLSearchParams(hash.replace(/^#/, "")).get("invite");
  return (found ?? "").trim();
}

/** Where an AI app's way back goes on once the account is made (`?return_to=`, which the sign-in
 * page carries here when only an invite lets anyone in); `null` for the hub's root. The engine
 * holds it to the hub's own paths. */
export function returnOf(search: string): string | null {
  return new URLSearchParams(search).get("return_to") || null;
}

/** The age the form asks for: the invite's plan's when a live invite says it, else the default
 * plan's. */
export const ageOf = (view: Extract<SignUpView, { kind: "form" }>) => (view.check?.live ? view.check.age : view.answer.age);

/** Whether the form may be sent now: every field filled, and while sign-ups are closed a live
 * invite. The engine checks each one again. */
export function sendable(view: Extract<SignUpView, { kind: "form" }>, person: PersonChoice): boolean {
  const filled =
    [person.username, person.email, person.first_name, person.last_name, person.password].every((value) => value.trim() !== "") &&
    person.age !== "";
  return filled && (view.answer.mode !== "closed" || view.check?.live === true);
}

/** Which field a refusal belongs to, so it is shown there (ui.md Q7); `undefined`: the form's. */
export function fieldOf(code: string): keyof PersonChoice | "invite" | undefined {
  if (code.startsWith("username_") || code === "invalid_username") return "username";
  if (code === "invalid_email" || code === "email_taken") return "email";
  if (code === "invalid_name") return "first_name";
  if (code === "too_young") return "age";
  if (code.startsWith("password_")) return "password";
  if (code === "invite_invalid" || code === "sign_up_closed") return "invite";
  if (code === "invite_for_another") return "email";
  return undefined;
}
