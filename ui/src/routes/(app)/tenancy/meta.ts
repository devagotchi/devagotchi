// The operator console in the navigation (ui.md U3): running this hosted hub as a service. Its
// engine domain is `engine/hub/src/tenancy/` (`tenancy/console/http.rs`); its tabs are the
// overview (`tenancy_usage_get` too), the customers and the staff. Only the hub's staff see it (`identity_session_get`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Operator",
  order: 95,
  icon: "shield",
  tabs: {
    overview: { label: "Overview", order: 1 },
    customers: { label: "Customers", order: 10 },
    plans: { label: "Plans & prices", order: 15 },
    staff: { label: "Staff", order: 20 },
  },
  audience: "staff",
} satisfies DomainMeta;
