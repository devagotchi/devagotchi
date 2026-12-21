// Notifications in the navigation (ui.md U3): turning this device's notifications on, a test, and
// the phone app. Its engine domain is `engine/hub/src/notify/` (`notify/http.rs`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Notifications",
  order: 30,
  icon: "phone",
  tabs: {},
} satisfies DomainMeta;
