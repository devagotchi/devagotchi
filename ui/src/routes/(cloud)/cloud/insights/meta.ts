// Cloud Admin, Insights: what the service did, as charts (ops_insights_get, the operator's
// analytics report): who came, who joined and how far, with which AI app, from where.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Insights",
  order: 5,
  icon: "chart",
  access: "insights:read",
  pages: { overview: { label: "Everything at once", order: 1 } },
} satisfies SectionMeta;
