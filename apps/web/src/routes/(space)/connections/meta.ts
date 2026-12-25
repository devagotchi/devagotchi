// Connections in the navigation (ui.md U3): the outside services the person's agents and apps
// call through the hub. Its engine domain is `apps/hub/src/connections/`
// (`connections/http.rs`); the screen is this folder's own page, with no tabs. Its switch is
// the module's (Cloud Admin › Service › Modules): off, the page leaves the navigation.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Connections",
  order: 30,
  icon: "link",
  flag: "connections.on",
  tabs: {},
} satisfies DomainMeta;
