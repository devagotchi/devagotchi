// Profiles as the engine answers them (`identity_profile_get`), typed by the generated client:
// a change to the Rust shape stops these from compiling.

import type { ProfileAnswer, UsernameAnswer } from "../../../api/generated/identity.ts";

/** The owner straight after the claim: a password, no username, Google offered. */
export const claimed: ProfileAnswer = {
  username: null,
  name: "Owner",
  email: null,
  email_verified: false,
  sign_in_email: "jesse@example.com",
  google: { offered: true, linked: false, href: "/auth/provider/google?return_to=%2Fwelcome&link=1" },
};

/** After Google filled them. */
export const filled: ProfileAnswer = {
  username: null,
  name: "Jesse Example",
  email: "jesse@example.com",
  email_verified: true,
  sign_in_email: null,
  google: { offered: true, linked: true, href: null },
};

export const free: UsernameAnswer = { name: "jesse", state: "free", message: "jesse is free: it is yours if you save" };
export const taken: UsernameAnswer = { name: "jesse", state: "taken", message: "jesse is taken; choose another" };
