// Cloud Admin, Revenue: the plans and prices customers choose from (`tenancy_plans_get`). An
// edition with billing lays its own meta.ts over this one, adding its payments page.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Revenue",
  order: 20,
  icon: "coins",
  access: "billing:read",
  pages: { plans: { label: "Plans & prices", order: 1 } },
} satisfies SectionMeta;
