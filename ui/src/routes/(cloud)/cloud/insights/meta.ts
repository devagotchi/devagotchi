// Cloud Admin, Activity: what the service did, as charts (ops_insights_get, the operator's
// analytics report): who came, who joined and how far, with which AI app, from where. Its folder
// keeps the engine's word for it (insights). Behind the release flag `analytics.dashboards` until
// its dashboards carry real figures (POA&M 110): off, the section is not in the menu.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Activity",
  order: 30,
  icon: "chart",
  access: "insights:read",
  flag: "analytics.dashboards",
  pages: { overview: { label: "Visitors and sign-ups", order: 1 } },
} satisfies SectionMeta;
