// What the claim's endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../api/call.ts";
import type { ClaimAnswer } from "../../api/generated/identity.ts";

const base = { password_min: 8, builtin_username: "admin", next: "/" };

export const fixtures = {
  open: { ...base, state: "open" } satisfies ClaimAnswer,
  master: { ...base, state: "master" } satisfies ClaimAnswer,
  done: { ...base, state: "done" } satisfies ClaimAnswer,
  notHere: { ...base, state: "not_here" } satisfies ClaimAnswer,
  code: "7K2M-Q9XD-4HTR-8BWN-3CVF-6PJA",
  wrongCode: new ApiError("wrong_code", "that claim code is wrong, expired or replaced by a newer one", "/claim", 403),
  tooYoung: new ApiError(
    "too_young",
    "You need to be 18 or older for this account. Nothing was saved; on a free plan, 16 is enough.",
    "/claim",
    400,
  ),
  taken: new ApiError("username_taken", "that username is taken; choose another", "/claim", 409),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
