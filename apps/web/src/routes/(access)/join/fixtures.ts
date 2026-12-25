// What the welcome page's endpoints answer, as recorded, typed against the generated client.

import { ApiError } from "../../../api/call.ts";
import type { WelcomeCheck } from "../../../api/generated/identity.ts";

export const fixtures = {
  check: {
    email: "grace@example.com",
    first_name: "Grace",
    plan_name: "Pro",
    receives: ["The Pro plan ($12 a month)", "Every machine you run", "Approvals on your phone", "Free for early-adopters until 2027-03-31", "Your own address: https://grace-hopper.hub.example.com"],
    note: "Grace, this one is for you. If you choose to accept this early access, you will receive full access during early release and testing.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    address: "https://grace-hopper.hub.example.com",
    password_min: 8,
  } satisfies WelcomeCheck,
  plain: {
    email: "lin@example.com",
    first_name: "Lin",
    plan_name: "Free",
    receives: ["The Free plan (Free)"],
    note: "",
    offers: [],
    address: null,
    password_min: 12,
  } satisfies WelcomeCheck,
  token: "dgl_3q8VxZ0pR2kLmN4sT6uW8yA1cE3gI5kM7oQ9sU1wY3a",
  invalid: new ApiError(
    "invalid_link",
    "This welcome link was used, has expired, or your password is set already. Sign in, or ask for a password reset.",
    "/auth/login",
    400,
  ),
  weak: new ApiError("password_weak", "that password is one of the most common; choose another", "/join", 400),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
