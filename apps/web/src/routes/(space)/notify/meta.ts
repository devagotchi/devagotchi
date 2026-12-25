// Notifications in the navigation (ui.md U3): turning this device's notifications on, a test, and
// the phone app. Its engine domain is `apps/hub/src/clients/notify/` (`notify/http.rs`). Behind the
// release flag `notify.push` until a push is proven on a real phone (POA&M 14): off, it is not in
// the navigation and its page is not shown.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Notifications",
  order: 30,
  icon: "phone",
  flag: "notify.push",
  tabs: {},
} satisfies DomainMeta;
