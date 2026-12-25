// What Customers › Add a customer's endpoints answer, as recorded, typed against the generated
// client: the form on a hub that sends mail and gives friendly addresses, and on one that does
// neither; a customer added and emailed, added with their link to hand over, added when the mail
// server refused; the engine's answers about an address; and the refusals.

import { ApiError } from "../../../../../api/call.ts";
import type { CustomerForm, CustomerMade, FieldAsks, InviteAddress } from "../../../../../api/generated/tenancy.ts";

/** What a customer is asked as the hub ships: everything. */
const everything: FieldAsks = { first_name: "required", last_name: "required", username: "required", email: "required", age: "required" };

const NOW = 1_800_000_000;

const NOTE = "If you choose to accept this early access, you will receive full access during early release and testing.";

const form: CustomerForm = {
  plans: [
    { id: "free", name: "Free", default: true, address: false },
    { id: "pro", name: "Pro", default: false, address: true },
  ],
  note: NOTE,
  mail: true,
  address_suffix: "hub.example.com",
  days: [1, 7, 30],
  days_default: 7,
  fields: everything,
  plan_fields: [
    { plan: "free", fields: everything },
    { plan: "pro", fields: everything },
  ],
};

const LINK = "https://app.example.com/join#dgl_3q8VxZ0pR2kLmN4sT6uW8yA1cE3gI5kM7oQ9sU1wY3a";

const message = {
  to: "grace@example.com",
  subject: "Your account is ready",
  receives: ["The Pro plan ($12 a month)", "Every machine you run", "Free for early-adopters", "Your own address: https://grace-hopper.hub.example.com"],
  note: `Grace, this one is for you. ${NOTE}`,
  offers: ["50% off for your first 3 months", "20% off for life"],
  body: [
    "Your account is ready.",
    `Grace, this one is for you. ${NOTE}`,
    "What you receive:\n- The Pro plan ($12 a month)\n- Every machine you run\n- Free for early-adopters\n- Your own address: https://grace-hopper.hub.example.com",
    "Your offers:\n- 50% off for your first 3 months\n- 20% off for life",
    `Choose your password within 7 days with this link; it works once:\n${LINK}`,
    "The team",
  ].join("\n\n"),
};

const made: CustomerMade = {
  account: "acct_grace",
  tenant: "t-0b6f9c2e-5d41-4a7b-9c3e-1f2a3b4c5d6e",
  name: "Grace Hopper",
  email: "grace@example.com",
  invite: "inv_abcdefghijklmnop",
  link: LINK,
  expires_at: NOW + 7 * 24 * 3600,
  mailed: true,
  message,
  address: {
    proposed: "https://grace-hopper.hub.example.com",
    given: true,
    answers: "https://grace-hopper.hub.example.com",
    message: "Your space answers at https://grace-hopper.hub.example.com.",
  },
};

const free: InviteAddress = {
  label: "grace-hopper",
  address: "https://grace-hopper.hub.example.com",
  state: "free",
  message: "https://grace-hopper.hub.example.com is free: their space gets it when they accept, unless it is taken first.",
  proposed: true,
};

export const fixtures = {
  form,
  plain: { ...form, mail: false, address_suffix: null } satisfies CustomerForm,
  /** Pro asks its customers no last name, and their first name as optional. */
  lean: { ...form, plan_fields: [{ plan: "free", fields: everything }, { plan: "pro", fields: { ...everything, first_name: "asked", last_name: "not_asked" } }] } satisfies CustomerForm,
  made,
  handedOver: { ...made, mailed: false, address: null } satisfies CustomerMade,
  mailRefused: { ...made, mailed: false, email_error: "the mail server refused the message: 550 mailbox unavailable" } satisfies CustomerMade,
  free,
  taken: { ...free, state: "taken", proposed: false, message: "https://grace-hopper.hub.example.com is taken: choose another." } satisfies InviteAddress,
  emailTaken: new ApiError("email_taken", "that email already has an account: find it in Customers › Accounts", "/cloud/customers/add", 409),
  notPermitted: new ApiError("not_permitted", "Your role does not include customers:manage. Nothing was changed.", "/cloud", 403),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
