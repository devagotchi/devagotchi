// Ops in the navigation (ui.md U3): what the hub records about itself and what each person's
// AI calls cost. Its engine domain is `engine/hub/src/ops/` (`ops/http.rs`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Ops",
  order: 90,
  icon: "gauge",
  tabs: {
    tokens: { label: "Tokens", order: 1 },
  },
} satisfies DomainMeta;
