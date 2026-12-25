// The welcome page's states (POA&M 325): reading what the welcome link gives, ready for the
// person's password (saving it while it goes), the link used or expired (sign in, or ask for a
// password reset), refused (the hub could not answer), and done (on to finish the account). What
// the link gives, the shortest password and every refusal are the engine's
// (`identity_welcome_check`, `identity_welcome_set`).

import type { ApiError } from "../../../api/call.ts";
import type { WelcomeCheck } from "../../../api/generated/identity.ts";

export type JoinView =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  /** The link works: what it gives, and the password to choose. */
  | { kind: "ready"; check: WelcomeCheck }
  /** No link, or one used, expired or unknown: the engine says only that it does not work. */
  | { kind: "spent" }
  /** The password is saved and the browser signed in: on to `next`. */
  | { kind: "done"; next: string };

/** The token a welcome link carries after its `#`; empty when there is none. */
export const tokenOf = (hash: string) => decodeURIComponent(hash.replace(/^#/, "")).trim();

/** The view a refusal leads to: a link that does not work, or the hub not answering. */
export const refusedView = (error: ApiError): JoinView => (error.code === "invalid_link" ? { kind: "spent" } : { kind: "refused", error });
