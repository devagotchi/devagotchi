// Apps in the navigation (ui.md U3): the AI apps connected to the person's account, their
// switches and their sessions. Its engine domain is identity's connected apps
// (`engine/hub/src/identity/apps/http.rs`); the screen is this folder's own page, with no tabs.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Apps",
  order: 20,
  icon: "plug",
  tabs: {},
} satisfies DomainMeta;
