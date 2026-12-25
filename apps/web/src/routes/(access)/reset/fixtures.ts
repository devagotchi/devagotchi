// What the reset's endpoints answer, as recorded, typed against the generated client.

import { ApiError } from "../../../api/call.ts";
import type { ResetAnswer } from "../../../api/generated/identity.ts";

export const fixtures = {
  mail: { mail: true, password_min: 8, sign_in: "/auth/login" } satisfies ResetAnswer,
  noMail: { mail: false, password_min: 8, sign_in: "/auth/login" } satisfies ResetAnswer,
  token: "dgl_3q8VxZ0pR2kLmN4sT6uW8yA1cE3gI5kM7oQ9sU1wY3a",
  invalid: new ApiError("invalid_link", "This reset link was used, has expired, or a newer one was sent. Ask for a new one.", "/reset", 400),
  weak: new ApiError("password_weak", "that password is one of the most common; choose another", "/reset", 400),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
