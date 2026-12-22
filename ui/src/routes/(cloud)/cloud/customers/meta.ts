// Cloud Admin, Customers: who is in, on which plan (`tenancy_console_get`), who helps run the hub
// (`authz_staff_get`) and what each role lets them do (`authz_roles_get`).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Customers",
  order: 10,
  icon: "people",
  access: "customers:read",
  pages: {
    accounts: { label: "Accounts", order: 1 },
    staff: { label: "Staff", order: 20, access: "staff:read" },
    roles: { label: "Roles", order: 30, access: "staff:read" },
  },
} satisfies SectionMeta;
