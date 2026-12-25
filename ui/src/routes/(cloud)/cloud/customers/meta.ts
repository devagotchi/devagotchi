// Cloud Admin, Customers: who is in, on which plan (`tenancy_console_get`), adding a customer
// directly (`tenancy_customer_form`, `tenancy_customer_make`, POA&M 325), who helps run the hub
// (`authz_staff_get`) and what each role lets them do (`authz_roles_get`).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Customers",
  order: 10,
  icon: "people",
  access: "customers:read",
  pages: {
    accounts: { label: "Accounts", order: 1 },
    add: { label: "Add a customer", order: 2, access: "customers:manage" },
    staff: { label: "Staff", order: 20, access: "staff:read" },
    roles: { label: "Roles", order: 30, access: "staff:read" },
  },
} satisfies SectionMeta;
