// Cloud Admin, Customers: who is in, on which plan (`tenancy_console_get`), and who helps run the hub.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Customers",
  order: 10,
  icon: "people",
  access: "customers:read",
  pages: {
    accounts: { label: "Accounts", order: 1 },
    staff: { label: "Staff", order: 20, access: "staff:read" },
  },
} satisfies SectionMeta;
