// Home in the navigation (ui.md U3): the person's dashboard, first. Its engine domains are the
// ones it reads: machines (`machines_list`), ops (`ops_tokens_get`), identity (`identity_apps_list`)
// and the client catalog (`connectors_list`) for connecting an AI.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Home",
  order: 0,
  icon: "home",
  tabs: {},
} satisfies DomainMeta;
