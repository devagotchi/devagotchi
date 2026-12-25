// What the sign-up's endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../../api/call.ts";
import type { FieldAsks, InviteCheck, SignUpAnswer, SpaceAddress } from "../../../api/generated/identity.ts";

/** What a customer is asked as the hub ships: everything. */
const everything: FieldAsks = { first_name: "required", last_name: "required", username: "required", email: "required", age: "required" };
/** As the operator may set it: no first name, the last name and the age optional. */
const lean: FieldAsks = { ...everything, first_name: "not_asked", last_name: "asked", age: "asked" };

const answer = (mode: string, age = 16, fields = everything): SignUpAnswer => ({ mode, password_min: 8, age, sign_in: "/auth/login", fields });

export const fixtures = {
  open: answer("open"),
  earlyAccess: answer("early_access"),
  closed: answer("closed"),
  none: answer("none", 18),
  /** Open, asking no first name and the last name and age as optional. */
  lean: answer("open", 16, lean),
  code: "9QKD-2M7X-HT4R-WB3C",
  live: { live: true, plan_name: "Pro", age: 18, fields: everything, cohort: "early-adopters" } satisfies InviteCheck,
  dead: { live: false, plan_name: null, age: 16, fields: everything, cohort: null } satisfies InviteCheck,
  /** A live invite to a plan whose customers are asked no age. */
  noAge: { live: true, plan_name: "Pro", age: 18, fields: { ...everything, age: "not_asked" }, cohort: null } satisfies InviteCheck,
  /** An invite sent to Grace, with what she receives, the team's note and her offers. */
  toGrace: {
    live: true,
    plan_name: "Pro",
    age: 18,
    fields: everything,
    cohort: "early-adopters",
    receives: ["The Pro plan ($12 a month)", "Every machine you run", "Approvals on your phone", "Free for early-adopters until 2027-03-31"],
    note: "If you choose to accept this early access, you will receive full access during early release and testing.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    email: "grace@example.com",
    account: false,
    yours: false,
  } satisfies InviteCheck,
  /** The same, giving her space a friendly address (POA&M 322), free now. */
  withAddress: {
    live: true,
    plan_name: "Pro",
    age: 18,
    fields: everything,
    cohort: "early-adopters",
    receives: ["The Pro plan ($12 a month)", "Free for early-adopters until 2027-03-31", "Your own address: https://grace-hopper.hub.example.test"],
    note: "If you choose to accept this early access, you will receive full access during early release and testing.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    email: "grace@example.com",
    account: false,
    yours: false,
    address: "https://grace-hopper.hub.example.test",
    address_free: true,
  } satisfies InviteCheck,
  /** The same, its address taken by another space since it was sent. */
  addressGone: {
    live: true,
    plan_name: "Pro",
    age: 18,
    fields: everything,
    cohort: "early-adopters",
    receives: ["The Pro plan ($12 a month)", "Free for early-adopters until 2027-03-31"],
    note: "If you choose to accept this early access, you will receive full access during early release and testing.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    email: "grace@example.com",
    account: false,
    yours: false,
    address: "https://grace-hopper.hub.example.test",
    address_free: false,
  } satisfies InviteCheck,
  /** What accepting it left: the friendly address given, or the random one kept. */
  given: {
    proposed: "https://grace-hopper.hub.example.test",
    given: true,
    answers: "https://grace-hopper.hub.example.test",
    message: "Your space answers at https://grace-hopper.hub.example.test.",
  } satisfies SpaceAddress,
  kept: {
    proposed: "https://grace-hopper.hub.example.test",
    given: false,
    answers: "https://quiet-falcon-17.hub.example.test",
    message:
      "https://grace-hopper.hub.example.test was taken before you accepted: your space answers at https://quiet-falcon-17.hub.example.test.",
  } satisfies SpaceAddress,
  forAnother: new ApiError("invite_for_another", "This invite was sent to another address: sign in with the account it was sent to, or ask for one to yours.", "/signup", 403),
  tooYoung: new ApiError("too_young", "You need to be 16 or older to make an account here. Nothing was saved.", "/signup", 400),
  closedRefusal: new ApiError("sign_up_closed", "sign-ups are closed here: an invite code lets you in", "/signup", 403),
  taken: new ApiError("email_taken", "that email already has an account; sign in instead", "/signup", 409),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
