// What the claim's endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../../api/call.ts";
import type { ClaimAnswer, FieldAsks } from "../../../api/generated/identity.ts";

/** What staff are asked as the hub ships: their names, username and email; never an age. */
const staff: FieldAsks = { first_name: "required", last_name: "required", username: "required", email: "required", age: "not_asked" };

const base = { password_min: 8, builtin_username: "admin", next: "/", mail: null, fields: staff };

export const fixtures = {
  open: { ...base, state: "open", mail: { owner_email: true, mail: true, minutes: 60 } } satisfies ClaimAnswer,
  openNoOwner: { ...base, state: "open", mail: { owner_email: false, mail: true, minutes: 60 } } satisfies ClaimAnswer,
  openNoMail: { ...base, state: "open", mail: { owner_email: true, mail: false, minutes: 60 } } satisfies ClaimAnswer,
  openNeither: { ...base, state: "open", mail: { owner_email: false, mail: false, minutes: 60 } } satisfies ClaimAnswer,
  master: { ...base, state: "master" } satisfies ClaimAnswer,
  /** The operator set staff asked no first name and the last name as optional. */
  masterFewer: { ...base, state: "master", fields: { ...staff, first_name: "not_asked", last_name: "asked" } } satisfies ClaimAnswer,
  done: { ...base, state: "done" } satisfies ClaimAnswer,
  notHere: { ...base, state: "not_here" } satisfies ClaimAnswer,
  code: "7K2M-Q9XD-4HTR-8BWN-3CVF-6PJA",
  wrongCode: new ApiError("wrong_code", "that claim code is wrong, expired or replaced by a newer one", "/claim", 403),
  taken: new ApiError("username_taken", "that username is taken; choose another", "/claim", 409),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
  alreadySent: new ApiError(
    "already_sent",
    "A claim link is already on its way to the owner's address. Open the newest email: each link works for its own hour, and this hub keeps at most three working at once.",
    "/claim",
    429,
  ),
  tooOften: new ApiError(
    "rate_limited",
    "A claim link was emailed too often in the last hour. Each link sent works for its own hour; ask again in an hour.",
    "/claim",
    429,
  ),
  mailFailed: new ApiError(
    "mail_failed",
    "This hub could not send the email: its mail server refused or did not answer. Whoever installed it can check its mail (check-mail) or print the link on its server (claim-link).",
    "/claim",
    502,
  ),
};
