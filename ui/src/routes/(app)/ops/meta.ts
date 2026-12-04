// Ops in the navigation (ui.md U3): what the hub records about itself and what each person's
// AI calls cost, hop by hop, with dev stats and the diagnostics export (`calls`). Its engine
// domain is `engine/hub/src/ops/` (`ops/http.rs`, `ops/diagnostics/http.rs`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Ops",
  order: 90,
  icon: "gauge",
  tabs: {
    tokens: { label: "Tokens", order: 1 },
    calls: { label: "Calls", order: 2 },
  },
} satisfies DomainMeta;
