// The staff screen's states as the engine answers them (`authz_staff_get`,
// apps/hub/src/identity/authz/staff/http.rs; `tenancy_role_link_make`), with made-up people.

import { ApiError } from "../../../../../api/call.ts";
import type { RoleChoice, StaffAnswer, StaffPerson } from "../../../../../api/generated/authz.ts";
import type { RoleLinkMade } from "../../../../../api/generated/tenancy.ts";

const choices: RoleChoice[] = [
  { id: "admin", name: "Admin", yours: true },
  { id: "billing", name: "Billing", yours: true },
  { id: "operations", name: "Operations", yours: true },
  { id: "read-only", name: "Read-only", yours: true },
  { id: "support", name: "Support", yours: true },
  { id: "support-lead", name: "Support lead", yours: true },
];

const jesse: StaffPerson = {
  account: "acct_jesse",
  name: "Jesse",
  you: true,
  grants: [{ role: "admin", role_name: "Admin", granted_by: "server", granted_at: 1796900000, expires_at: null, expired: false }],
};

const avery: StaffPerson = {
  account: "acct_avery",
  name: "Avery",
  you: false,
  grants: [
    { role: "read-only", role_name: "Read-only", granted_by: "Jesse", granted_at: 1796950000, expires_at: null, expired: false },
    { role: "support", role_name: "Support", granted_by: "Jesse", granted_at: 1796960000, expires_at: 1801353600, expired: false },
  ],
};

const robin: StaffPerson = {
  account: "acct_robin",
  name: "Robin",
  you: false,
  grants: [{ role: "billing", role_name: "Billing", granted_by: "Jesse", granted_at: 1796000000, expires_at: 1796500000, expired: true }],
};

/** The operator's view: three people, one role running until a day, one that ran out. */
export const staff: StaffAnswer = { people: [jesse, avery, robin], roles: choices, can_change: true };

/** A Read-only member's view: nothing to change. */
export const asStaff: StaffAnswer = {
  people: [
    { ...jesse, you: false },
    { ...avery, you: true },
    robin,
  ],
  roles: choices.map((choice) => ({ ...choice, yours: choice.id === "read-only" })),
  can_change: false,
};

/** Someone who may give roles but not Admin (a Support lead). */
export const lead: StaffAnswer = {
  ...staff,
  roles: choices.map((choice) => ({ ...choice, yours: !["admin", "billing", "operations"].includes(choice.id) })),
};

/** Nobody holds a role yet: the owner alone runs the hub. */
export const empty: StaffAnswer = { people: [], roles: choices, can_change: true };

/** A Read-only link, as the engine answers it, shown once. */
export const staffLink: RoleLinkMade = {
  link: "https://hub.example.org/account/role#dgl_0123456789abcdefghijklmnopqrstuvwxyzABCDE",
  role: "staff",
  minutes: 15,
};

/** Signed out or not on the staff: the engine answers as for an unknown page. */
export const notFound = new ApiError("not_found", "Nothing here.", "/", 404);

/** A role past the giver's own permissions. */
export const beyond = new ApiError(
  "beyond_your_permissions",
  "You do not hold billing:manage, so you cannot give, take or change a role that does.",
  "/cloud/customers/staff",
  403,
);
