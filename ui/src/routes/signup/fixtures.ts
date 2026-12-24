// What the sign-up's endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../api/call.ts";
import type { InviteCheck, SignUpAnswer } from "../../api/generated/identity.ts";

const answer = (mode: string, age = 16): SignUpAnswer => ({ mode, password_min: 8, age, sign_in: "/auth/login" });

export const fixtures = {
  open: answer("open"),
  earlyAccess: answer("early_access"),
  closed: answer("closed"),
  none: answer("none", 18),
  code: "9QKD-2M7X-HT4R-WB3C",
  live: { live: true, plan_name: "Pro", age: 18, cohort: "early-adopters" } satisfies InviteCheck,
  dead: { live: false, plan_name: null, age: 16, cohort: null } satisfies InviteCheck,
  /** An invite sent to Grace, with what she receives, the team's note and her offers. */
  toGrace: {
    live: true,
    plan_name: "Pro",
    age: 18,
    cohort: "early-adopters",
    receives: ["The Pro plan ($12 a month)", "Every machine you run", "Approvals on your phone", "Free for early-adopters until 2027-03-31"],
    note: "If you choose to accept this early access, you will receive full access during early release and testing.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    email: "grace@example.com",
    account: false,
    yours: false,
  } satisfies InviteCheck,
  forAnother: new ApiError("invite_for_another", "This invite was sent to another address: sign in with the account it was sent to, or ask for one to yours.", "/signup", 403),
  tooYoung: new ApiError("too_young", "You need to be 16 or older to make an account here. Nothing was saved.", "/signup", 400),
  closedRefusal: new ApiError("sign_up_closed", "sign-ups are closed here: an invite code lets you in", "/signup", 403),
  taken: new ApiError("email_taken", "that email already has an account; sign in instead", "/signup", 409),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
