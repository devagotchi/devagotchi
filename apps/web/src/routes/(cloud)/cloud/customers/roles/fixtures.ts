// The roles screen's states as the engine answers them (`authz_roles_get`,
// apps/hub/src/identity/authz/roles/http.rs): the five built-in roles with the permissions the code gives
// them, one role of the service's own, and the permissions by area with the engine's plain words.

import { ApiError } from "../../../../../api/call.ts";
import type { AreaView, RoleView, RolesAnswer } from "../../../../../api/generated/authz.ts";

/** The permissions by area, as apps/hub/src/identity/authz/model.rs words them. */
export const areas: AreaView[] = [
  {
    id: "service",
    label: "The service",
    permissions: [
      { id: "service:read", label: "See the service's overview: what is set up and how it runs.", offered: true },
      { id: "service:manage", label: "Change how the service runs: who may sign up, its addresses, its updates.", offered: true },
      { id: "settings:manage", label: "Change the hub's own settings: sign-in, email, measurements.", offered: true },
    ],
  },
  {
    id: "customers",
    label: "Customers",
    permissions: [
      { id: "customers:read", label: "See the customers and their accounts.", offered: true },
      { id: "customers:manage", label: "Add a customer, let one in, move one to a plan, comp one for a while, suspend and resume one, send a welcome again, write notes.", offered: true },
    ],
  },
  {
    id: "billing",
    label: "Plans and billing",
    permissions: [
      { id: "plans:manage", label: "Change the plans and prices customers choose from.", offered: true },
      { id: "billing:read", label: "See plans, payments, subscriptions and invoices.", offered: true },
      { id: "billing:manage", label: "Connect payment providers, refund, change a subscription.", offered: true },
    ],
  },
  {
    id: "providers",
    label: "Providers",
    permissions: [
      { id: "providers:read", label: "See the providers the service runs on.", offered: true },
      { id: "providers:manage", label: "Connect, check, choose and disconnect providers.", offered: true },
    ],
  },
  {
    id: "staff",
    label: "Staff and roles",
    permissions: [
      { id: "staff:read", label: "See who helps run the service, their roles and what each role allows.", offered: true },
      { id: "staff:manage", label: "Invite staff, give them roles for good or until a day, take roles away.", offered: true },
      { id: "roles:manage", label: "Make, change and delete the service's own roles.", offered: true },
    ],
  },
  {
    id: "insights",
    label: "Measurements and audit",
    permissions: [
      { id: "insights:read", label: "See the service's measurements: visits, sign-ups, usage.", offered: true },
      { id: "audit:read", label: "Read the record of every change.", offered: true },
    ],
  },
  {
    id: "support",
    label: "Support",
    permissions: [
      { id: "support:access", label: "Open a customer's space with their consent, for a time.", offered: true },
      { id: "support:act-as", label: "Act as a customer for a ticket and a reason, for a time, as they see.", offered: false },
    ],
  },
];

const offered = areas.flatMap((area) => area.permissions.filter((permission) => permission.offered).map((permission) => permission.id));
const reads = offered.filter((id) => id.endsWith(":read"));

const builtin: RoleView[] = [
  { id: "admin", name: "Admin", description: "Runs the service: every permission a role can hold.", builtin: true, permissions: offered, holders: 1 },
  {
    id: "billing",
    name: "Billing",
    description: "Plans, prices, payments and the customers they concern.",
    builtin: true,
    permissions: ["service:read", "customers:read", "plans:manage", "billing:read", "billing:manage", "insights:read"],
    holders: 0,
  },
  {
    id: "operations",
    name: "Operations",
    description: "Keeps the service running: its providers, settings, measurements and who may sign up.",
    builtin: true,
    permissions: ["service:read", "service:manage", "customers:read", "settings:manage", "providers:read", "providers:manage", "insights:read", "audit:read"],
    holders: 0,
  },
  { id: "read-only", name: "Read-only", description: "Sees everything staff can see and changes nothing.", builtin: true, permissions: reads, holders: 2 },
  {
    id: "support",
    name: "Support",
    description: "Helps customers: sees their accounts, opens a space only with their consent.",
    builtin: true,
    permissions: ["service:read", "customers:read", "staff:read", "audit:read", "support:access"],
    holders: 1,
  },
];

/** A role of the service's own that two people hold. */
export const lead: RoleView = {
  id: "support-lead",
  name: "Support lead",
  description: "Leads support: sees customers and staff, gives the Support role.",
  builtin: false,
  permissions: ["service:read", "customers:read", "staff:read", "staff:manage", "audit:read", "support:access"],
  holders: 2,
};

/** A role of the service's own that nobody holds yet. */
export const finance: RoleView = {
  id: "finance",
  name: "Finance",
  description: "",
  builtin: false,
  permissions: ["billing:read", "insights:read"],
  holders: 0,
};

/** The operator's view: every role, theirs to change. */
export const roles: RolesAnswer = {
  roles: [...builtin, finance, lead],
  areas,
  can_change: true,
  yours: [...offered, "support:act-as"],
};

/** A hub with only the built-in roles. */
export const builtinOnly: RolesAnswer = { ...roles, roles: builtin };

/** A staff member who sees the roles and changes nothing (Read-only). */
export const asStaff: RolesAnswer = { ...roles, can_change: false, yours: reads };

/** Someone who may change roles but holds only some permissions (a Support lead with roles:manage). */
export const partial: RolesAnswer = { ...roles, yours: [...lead.permissions, "roles:manage"] };

/** Signed out or not on the staff: the engine answers as for an unknown page. */
export const notFound = new ApiError("not_found", "Nothing here.", "/", 404);

/** A role made with a name another role has. */
export const nameTaken = new ApiError("role_exists", "A role is called Finance already: choose another name.", "/cloud/customers/roles", 409);

/** A role someone holds, asked to be deleted. */
export const held = new ApiError("role_held", "2 people hold this role: take it from them first.", "/cloud/customers/roles", 409);
