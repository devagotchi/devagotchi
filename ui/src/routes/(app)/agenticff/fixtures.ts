// The hub's answers the projects overview is drawn from in its stories and tests, shaped as
// agenticff_boards_list answers (generated/agenticff.ts). Times are milliseconds on the hub's clock.

import type { BoardsAnswer } from "../../../api/generated/agenticff.ts";

/** The hub's clock when these were read. */
export const NOW = Date.UTC(2026, 11, 20, 10, 0, 0);
const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;

/** Three boards: agents at work on two, one of them stopped answering, and approvals waiting. */
export const busy: BoardsAnswer = {
  server_now: NOW,
  boards: [
    {
      project: "shop",
      name: "Shop app",
      open: 14,
      working: 3,
      blocked: 3,
      ready: 6,
      waiting_on_you: 2,
      done_today: 5,
      updated_at: NOW - 12 * SECOND,
      agents: [
        {
          holder: "claude",
          ticket: "shop-12",
          title: "Checkout page loads twice",
          heartbeat_at: NOW - 12 * SECOND,
          lease_expires_at: NOW + 4 * MINUTE,
          lease_expired: false,
          anchor: "dabo · prod · github.com/sam/shop · claude (session 4f2a)",
        },
        {
          holder: "codex",
          ticket: "shop-15",
          title: "Send a receipt email after checkout",
          heartbeat_at: NOW - 41 * SECOND,
          lease_expires_at: NOW + 3 * MINUTE,
          lease_expired: false,
          anchor: null,
        },
        {
          holder: "build-bot",
          ticket: "shop-18",
          title: "Run the nightly tests",
          heartbeat_at: null,
          lease_expires_at: NOW + 5 * MINUTE,
          lease_expired: false,
          anchor: null,
        },
      ],
    },
    {
      project: "site",
      name: "Website",
      open: 4,
      working: 1,
      blocked: 0,
      ready: 3,
      waiting_on_you: 1,
      done_today: 0,
      updated_at: NOW - 6 * MINUTE,
      agents: [
        {
          holder: "claude",
          ticket: "site-7",
          title: "Fix the broken links on the pricing page",
          heartbeat_at: NOW - 9 * MINUTE,
          lease_expires_at: NOW - 2 * MINUTE,
          lease_expired: true,
          anchor: "office-pc · github.com/sam/site",
        },
      ],
    },
    {
      project: "lab",
      name: "Home lab",
      open: 0,
      working: 0,
      blocked: 0,
      ready: 0,
      waiting_on_you: 0,
      done_today: 2,
      updated_at: NOW - 3 * HOUR,
      agents: [],
    },
  ],
};

/** Boards with nothing at work and nothing waiting. */
export const calm: BoardsAnswer = {
  server_now: NOW,
  boards: [
    {
      project: "site",
      name: "Website",
      open: 3,
      working: 0,
      blocked: 1,
      ready: 2,
      waiting_on_you: 0,
      done_today: 1,
      updated_at: NOW - 2 * HOUR,
      agents: [],
    },
  ],
};

/** A person with no boards yet. */
export const none: BoardsAnswer = { server_now: NOW, boards: [] };
