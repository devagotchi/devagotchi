// The welcome page's state: reading the profile, refused, or shown with it. The username's state
// is the engine's (`identity_username_check`), for exactly the name it names.

import type { ApiError } from "../../../api/call.ts";
import type { AgeAnswer, ProfileAnswer, ProfileSet, UsernameAnswer } from "../../../api/generated/identity.ts";

export type WelcomeState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; profile: ProfileAnswer };

/** What the person chose, as the form holds it: everything every account says (ADR 0020). */
export type ProfileChoice = {
  username: string;
  first_name: string;
  last_name: string;
  email: string;
  age: AgeAnswer | "";
};

/** Whether the form may be saved: a takeable username, each name this kind of account requires
 * (`profile.fields`, the operator's sign-up fields), an email when the password signs in with none,
 * and an age when it is required. The engine checks each one again. */
export const complete = (profile: ProfileAnswer, choice: ProfileChoice) =>
  (profile.fields.first_name !== "required" || choice.first_name.trim() !== "") &&
  (profile.fields.last_name !== "required" || choice.last_name.trim() !== "") &&
  (profile.sign_in_email !== null || choice.email.trim() !== "") &&
  (profile.fields.age !== "required" || choice.age !== "");

/** The choice as the engine takes it: what the form did not ask left empty, no age when none was
 * chosen. */
export function profileOf(profile: ProfileAnswer, choice: ProfileChoice): ProfileSet {
  const asked = (field: "first_name" | "last_name") => (profile.fields[field] === "not_asked" ? "" : choice[field]);
  return {
    username: choice.username,
    first_name: asked("first_name"),
    last_name: asked("last_name"),
    email: choice.email || null,
    age: profile.fields.age === "not_asked" || choice.age === "" ? null : choice.age,
  };
}

/** A username as the engine keeps it: trimmed and lowercase. */
export const kept = (typed: string) => typed.trim().toLowerCase();

/** Whether `check` says `typed` may be saved: free or theirs, for that very name. */
export const takeable = (check: UsernameAnswer | undefined, typed: string) =>
  check !== undefined && check.name === kept(typed) && (check.state === "free" || check.state === "yours");

/** A first suggestion when they have none: from their name unless it is a placeholder, else
 * from their address. Only a suggestion: the engine checks it like any other. */
export function suggestion(profile: ProfileAnswer): string {
  if (profile.username) return profile.username;
  const placeholder = ["owner", "your account", ""].includes(profile.name.trim().toLowerCase());
  const source = placeholder ? (profile.sign_in_email ?? profile.email ?? "").split("@")[0] ?? "" : profile.name;
  return source
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 32);
}
