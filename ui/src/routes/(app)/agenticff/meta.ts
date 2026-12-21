// Projects in the navigation (ui.md U3): the person's boards, the agents at work on them, each
// ticket's story and the approvals that wait for them, phone first. Its engine domain is
// `engine/hub/src/agenticff/` (`agenticff/http/app.rs`).

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Projects",
  order: 2,
  icon: "board",
  tabs: {},
} satisfies DomainMeta;
