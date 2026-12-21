// The hub's answers one ticket's page is drawn from in its stories and tests, shaped as
// agenticff_ticket_get, _note and _change answers (generated/agenticff.ts). Times are milliseconds
// on the hub's clock.

import type { TicketAnswer } from "../../../../api/generated/agenticff.ts";

/** The hub's clock when these were read. */
export const NOW = Date.UTC(2026, 11, 20, 10, 0, 0);
const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;

/** A bug an agent is working on, seen three times, with its notes, its history and its links. */
export const working: TicketAnswer = {
  project: "shop",
  ticket: {
    card: {
      id: "shop-12",
      kind: "bug",
      title: "Checkout page loads twice",
      state: "in_progress",
      priority: 0,
      labels: ["checkout", "frontend"],
      holder: "claude",
      heartbeat_at: NOW - 12 * SECOND,
      lease_expired: false,
      blocked_by: [],
      anchor: "dabo · prod · github.com/sam/shop · claude (session 4f2a)",
      occurrences: 3,
      updated_at: NOW - 12 * SECOND,
      closed_at: null,
    },
    description: "On a slow phone the checkout page loads twice, and the second load drops the coupon.\n\nTo see it:\n1. Add anything to the cart\n2. Open checkout on a slow connection\n\nThe log says <b>render twice</b> & nothing else.",
    assignee: null,
    parent: "shop-1",
    created_by: "sam",
    created_at: NOW - 3 * HOUR,
    version: 7,
    approval: null,
  },
  notes: [
    { seq: 4101, author: "claude", kind: "progress", body: "Found it: the page mounts its cart twice when the connection is slow.", to: null, at: NOW - 40 * MINUTE },
    { seq: 4120, author: "sam", kind: "question", body: "Does this also explain the lost coupons?", to: "claude", at: NOW - 25 * MINUTE },
    { seq: 4133, author: "claude", kind: "handoff", body: "Yes. The fix is ready;\ncodex, please run the checkout tests.", to: "codex", at: NOW - 5 * MINUTE },
  ],
  events: [
    { seq: 4180, at: NOW - 12 * SECOND, actor: "claude", action: "heartbeat" },
    { seq: 4133, at: NOW - 5 * MINUTE, actor: "claude", action: "note" },
    { seq: 4120, at: NOW - 25 * MINUTE, actor: "sam", action: "note" },
    { seq: 4090, at: NOW - 50 * MINUTE, actor: "claude", action: "claim" },
    { seq: 3001, at: NOW - 3 * HOUR, actor: "sam", action: "create" },
  ],
  depends_on: [],
  dependents: [
    { id: "shop-16", title: "Show the delivery date on the order page", state: "open", kind: "blocks" },
    { id: "shop-17", title: "Refunds from the admin page", state: "blocked", kind: "blocks" },
  ],
  children: [{ id: "shop-22", title: "Keep the coupon across a reload", state: "closed", kind: "parent" }],
  can_change: true,
  undo_until: null,
  server_now: NOW,
  you: "300000000000000001",
};

/** The same ticket a moment after the person closed it: the undo still open for eight seconds. */
export const justClosed: TicketAnswer = {
  ...working,
  ticket: {
    ...working.ticket,
    card: { ...working.ticket.card, state: "closed", holder: null, heartbeat_at: null, closed_at: NOW, updated_at: NOW },
    version: 8,
  },
  undo_until: NOW + 8 * SECOND,
};

/** Closed two hours ago: it can be reopened. */
export const closed: TicketAnswer = {
  ...justClosed,
  ticket: { ...justClosed.ticket, card: { ...justClosed.ticket.card, closed_at: NOW - 2 * HOUR, updated_at: NOW - 2 * HOUR } },
  undo_until: null,
};

/** Taken on by the person: it can be given back. */
export const assigned: TicketAnswer = {
  ...working,
  ticket: { ...working.ticket, assignee: "sam", version: 8 },
};

/** A ticket the person may read but not change. */
export const readOnly: TicketAnswer = { ...working, can_change: false };

/** An approval an agent asked for, waiting on the person, that waits on another ticket. */
export const approval: TicketAnswer = {
  project: "shop",
  ticket: {
    card: {
      id: "shop-21",
      kind: "approval",
      title: "Deploy the checkout fix to production",
      state: "open",
      priority: 1,
      labels: ["deploy"],
      holder: null,
      heartbeat_at: null,
      lease_expired: false,
      blocked_by: ["shop-12"],
      anchor: null,
      occurrences: 1,
      updated_at: NOW - 2 * MINUTE,
      closed_at: null,
    },
    description: "What: deploy shop@4f2a to production\nWhy: the checkout fix is tested\nUndo: deploy shop@9c1e again",
    assignee: null,
    parent: null,
    created_by: "claude",
    created_at: NOW - 2 * MINUTE,
    version: 1,
    approval: { what: "Deploy shop@4f2a to production", why: "The checkout fix is tested and ready.", undo: "Deploy shop@9c1e again." },
  },
  notes: [],
  events: [{ seq: 4190, at: NOW - 2 * MINUTE, actor: "claude", action: "create" }],
  depends_on: [{ id: "shop-12", title: "Checkout page loads twice", state: "in_progress", kind: "blocks" }],
  dependents: [],
  children: [],
  can_change: true,
  undo_until: null,
  server_now: NOW,
  you: "300000000000000001",
};

/** A holder that stopped answering. */
export const lapsed: TicketAnswer = {
  ...working,
  ticket: { ...working.ticket, card: { ...working.ticket.card, holder: "claude", heartbeat_at: NOW - 14 * MINUTE, lease_expired: true } },
};

/** A new ticket: no notes, no history to speak of, no links, no description. */
export const fresh: TicketAnswer = {
  ...approval,
  ticket: {
    ...approval.ticket,
    card: { ...approval.ticket.card, id: "shop-30", kind: "task", title: "Add a dark theme", labels: [], blocked_by: [], priority: 3 },
    description: "",
    approval: null,
  },
  events: [],
  depends_on: [],
};
