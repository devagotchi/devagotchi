// The page where a person answers what their AI asked for (ui.md U3). Its engine domain is
// `apps/hub/src/agenticff/input/` (`input/http.rs`). A person reaches it by the link their AI hands
// them (`/input?request=<id>`); opened without one, it says so. No tabs, and last in order.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Requests",
  order: 100,
  icon: "key",
  tabs: {},
} satisfies DomainMeta;
