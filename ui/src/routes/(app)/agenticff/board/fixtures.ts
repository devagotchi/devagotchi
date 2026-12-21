// The hub's answers one board's page is drawn from in its stories and tests, shaped as
// agenticff_board_get answers (generated/agenticff.ts). Times are milliseconds on the hub's clock.

import type { BoardAnswer, BoardSummary, TicketCard } from "../../../../api/generated/agenticff.ts";

/** The hub's clock when these were read. */
export const NOW = Date.UTC(2026, 11, 20, 10, 0, 0);
const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;

const card = (fields: Partial<TicketCard> & Pick<TicketCard, "id" | "title">): TicketCard => ({
  kind: "task",
  state: "open",
  priority: 2,
  labels: [],
  holder: null,
  heartbeat_at: null,
  lease_expired: false,
  blocked_by: [],
  anchor: null,
  occurrences: 1,
  updated_at: NOW - HOUR,
  closed_at: null,
  ...fields,
});

const summary: BoardSummary = {
  project: "shop",
  name: "Shop app",
  open: 7,
  working: 3,
  blocked: 2,
  ready: 2,
  waiting_on_you: 2,
  done_today: 1,
  updated_at: NOW - 12 * SECOND,
  agents: [],
};

/** A board in full swing: held tickets (one gone quiet), blocked ones, ready ones, a repeated
 *  failure and what was done. */
export const busy: BoardAnswer = {
  board: summary,
  head_seq: 4182,
  server_now: NOW,
  you: "300000000000000001",
  tickets: [
    card({
      id: "shop-12",
      kind: "bug",
      title: "Checkout page loads twice",
      state: "in_progress",
      priority: 0,
      labels: ["checkout", "frontend"],
      holder: "claude",
      heartbeat_at: NOW - 12 * SECOND,
      anchor: "dabo · prod · github.com/sam/shop · claude (session 4f2a)",
      occurrences: 3,
      updated_at: NOW - 12 * SECOND,
    }),
    card({
      id: "shop-15",
      title: "Send a receipt email after checkout",
      state: "in_progress",
      priority: 1,
      labels: ["email"],
      holder: "codex",
      heartbeat_at: NOW - 41 * SECOND,
      updated_at: NOW - 41 * SECOND,
    }),
    card({
      id: "shop-9",
      title: "Move the product images to the new storage",
      state: "in_progress",
      priority: 1,
      holder: "claude",
      heartbeat_at: NOW - 14 * MINUTE,
      lease_expired: true,
      updated_at: NOW - 14 * MINUTE,
    }),
    card({ id: "shop-16", title: "Show the delivery date on the order page", priority: 1, labels: ["frontend"], blocked_by: ["shop-15"] }),
    card({ id: "shop-17", title: "Refunds from the admin page", priority: 2, labels: ["payments"], blocked_by: ["shop-12", "shop-15"] }),
    card({ id: "shop-20", title: "Add a search box to the catalog", priority: 2, labels: ["frontend", "search"] }),
    card({ id: "shop-21", kind: "approval", title: "Deploy the checkout fix to production", priority: 1, labels: ["deploy"] }),
    card({
      id: "shop-8",
      title: "Write the privacy page",
      state: "closed",
      priority: 3,
      labels: ["content"],
      updated_at: NOW - 2 * HOUR,
      closed_at: NOW - 2 * HOUR,
    }),
  ],
};

/** A board with no tickets yet. */
export const empty: BoardAnswer = {
  board: { ...summary, project: "lab", name: "Home lab", open: 0, working: 0, blocked: 0, ready: 0, waiting_on_you: 0, done_today: 0 },
  head_seq: 0,
  server_now: NOW,
  you: "300000000000000001",
  tickets: [],
};
