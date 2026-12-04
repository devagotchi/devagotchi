// Machines in the navigation (ui.md U3): the person's machines, and adding one. Its engine domain
// is `engine/hub/src/machines/` (`machines/http.rs`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Machines",
  order: 10,
  icon: "server",
  tabs: {
    add: { label: "Add a machine", order: 1 },
  },
} satisfies DomainMeta;
