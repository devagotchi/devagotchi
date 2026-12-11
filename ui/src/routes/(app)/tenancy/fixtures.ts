// The answers the operator console's stories and tests show, typed against the generated
// tenancy types: a change to the Rust shape stops these from compiling. They are shaped as
// `engine/hub/src/tenancy/console/http.rs` writes them, with made-up customers and staff.

import { ApiError } from "../../../api/call.ts";
import type { ConsoleAnswer, CustomerRow, PlanChoice, RoleLinkMade, StaffRow } from "../../../api/generated/tenancy.ts";

const plans: PlanChoice[] = [
  { id: "free", name: "Free", default: true },
  { id: "pro", name: "Pro", default: false },
];

/** Someone whose Claude made their account this morning, waiting to be let in. */
export const waiting: CustomerRow = {
  tenant: "t-6a1f0c2e-0d4b-4f3a-9a51-6c0b9e4f2d11",
  waiting: true,
  since: 1796990400,
  plan: null,
  basis: "standard",
  cohort: "",
  ends_at: null,
  secured: false,
  sign_ins: [],
  made_by: "Claude",
  last_active: 1796994000,
  clients: 1,
  hosts: ["quiet-river-42.hub.example.org"],
};

/** A friend, comped on Pro until the end of January. */
export const comped: CustomerRow = {
  tenant: "t-1b7d2e90-5c3a-4e1f-8b62-2f9a0c4d7e33",
  waiting: false,
  since: 1796380800,
  plan: "pro",
  basis: "comped",
  cohort: "friends",
  ends_at: 1801353600,
  secured: true,
  sign_ins: ["google (sam@example.com)"],
  made_by: null,
  last_active: 1796990000,
  clients: 2,
  hosts: ["sam.hub.example.org"],
};

const me: StaffRow = {
  account: "dg_jesse",
  name: "Jesse",
  role: "operator",
  granted_by: "server",
  granted_at: 1796900000,
  you: true,
};

const helper: StaffRow = {
  account: "dg_avery",
  name: "Avery",
  role: "staff",
  granted_by: "Jesse",
  granted_at: 1796950000,
  you: false,
};

/** The operator's console: one customer waiting, one comped, two staff. */
export const console: ConsoleAnswer = {
  can_change: true,
  sign_up: "early_access",
  customers: [waiting, comped],
  staff: [me, helper],
  plans,
};

/** The same console as a staff member sees it: nothing to change. */
export const asStaff: ConsoleAnswer = {
  ...console,
  can_change: false,
  staff: [
    { ...me, you: false },
    { ...helper, you: true },
  ],
};

/** A hub nobody has joined yet, run by its operator alone. */
export const empty: ConsoleAnswer = {
  can_change: true,
  sign_up: "open",
  customers: [],
  staff: [],
  plans,
};

/** A staff link, as the engine answers it, shown once. */
export const staffLink: RoleLinkMade = {
  link: "https://hub.example.org/account/role#dgl_0123456789abcdefghijklmnopqrstuvwxyzABCDE",
  role: "staff",
  minutes: 15,
};

/** Signed out or not on the staff: the engine answers as for an unknown page. */
export const notFound = new ApiError("not_found", "Nothing here.", "/", 404);

/** Staff who pressed a change. */
export const needsOperator = new ApiError(
  "needs_operator",
  "Only an operator can change this. Nothing was changed.",
  "/tenancy/customers",
  403,
);
