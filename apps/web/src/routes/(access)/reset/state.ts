// The reset page's states (phase 2 of ADR 0020's work): reading whether the hub can mail a link,
// asking for one, told it is on its way, choosing the new password with the link's token, done.
// Whether mail works and the shortest password are the engine's (`identity_password_reset_get`).

import type { ApiError } from "../../../api/call.ts";
import type { ResetAnswer } from "../../../api/generated/identity.ts";

export type ResetView =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  /** No token: ask for a link, when this hub can send one. */
  | { kind: "ask"; answer: ResetAnswer }
  /** Asked: a link goes to the address if it has an account, said the same either way. */
  | { kind: "asked"; minutes: number }
  /** The link's token: choose the new password. */
  | { kind: "set"; answer: ResetAnswer; token: string }
  | { kind: "done"; next: string };

/** The token a reset link carries after its `#`; empty when there is none. */
export const tokenOf = (hash: string) => decodeURIComponent(hash.replace(/^#/, "")).trim();

/** The view an answer of `identity_password_reset_get` opens, with the link's token. */
export const viewOf = (answer: ResetAnswer, token: string): ResetView =>
  token ? { kind: "set", answer, token } : { kind: "ask", answer };
