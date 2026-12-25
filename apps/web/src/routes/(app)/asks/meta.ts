// What waits for the person, in the navigation (ui.md U3): every ask from every place the hub
// asks (`asks_list`, `apps/hub/src/agenticff/input/asks/`), one page each to answer it.
import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Asks",
  order: 1,
  icon: "bell",
  tabs: {},
} satisfies DomainMeta;
