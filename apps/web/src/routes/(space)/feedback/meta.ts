// The page where a person writes feedback (ui.md U3). Its engine domain is
// `apps/hub/src/ops/feedback/` (`feedback/http.rs`); the MCP tool `give_feedback` hands people its
// link. No tabs, and last in order.

import type { DomainMeta } from "../domain.ts";

export const meta = {
  label: "Feedback",
  order: 110,
  icon: "message",
  tabs: {},
} satisfies DomainMeta;
