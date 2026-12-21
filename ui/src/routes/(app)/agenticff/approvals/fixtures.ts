// The hub's answers the approvals page is drawn from in its stories and tests, shaped as
// agenticff_approvals_list, agenticff_approval_decide and agenticff_standing_revoke answer them
// (generated/agenticff.ts): a change to the Rust shape stops these from compiling. Times are
// milliseconds on the hub's clock, as the board keeps them.

import type { ApprovalView, ApprovalsAnswer, StandingView, SuggestionView } from "../../../../api/generated/agenticff.ts";

/** The hub's clock when these were read. */
export const NOW = 1_797_000_000_000;
const MINUTE = 60_000;
const DAY = 24 * 60 * MINUTE;

/** Asked longest ago: a restart on a lab machine, with what, why and how to undo it. */
export const restart: ApprovalView = {
  project: "dabo",
  id: "t-31",
  title: "Restart the web server on lab",
  parts: {
    what: "sudo systemctl restart nginx",
    why: "The new certificate takes effect only after a restart.",
    undo: "Nothing to undo: the server is back by itself within seconds.",
  },
  description:
    "What: sudo systemctl restart nginx\nWhy: The new certificate takes effect only after a restart.\nUndo: Nothing to undo: the server is back by itself within seconds.",
  asked_by: "codex",
  asked_at: NOW - 12 * MINUTE,
  version: 3,
  kind: "restart",
  target: "lab",
  can_always: true,
};

/** A deploy the person's own AI asks for. */
export const deploy: ApprovalView = {
  project: "site",
  id: "t-12",
  title: "Put the site live",
  parts: {
    what: "git push production main",
    why: "The release passed its checks and you asked for it to go live today.",
    undo: "Push the version before it again: git push production v1.8.2 --force",
  },
  description:
    "What: git push production main\nWhy: The release passed its checks and you asked for it to go live today.\nUndo: Push the version before it again: git push production v1.8.2 --force",
  asked_by: "ai",
  asked_at: NOW - 4 * MINUTE,
  version: 3,
  kind: "deploy",
  target: "production",
  can_always: true,
};

/** A request whose description does not read one way: shown whole, never approved ahead of time. */
export const cleanUp: ApprovalView = {
  project: "site",
  id: "t-40",
  title: "Clean the build caches",
  parts: null,
  description:
    "Clean the build caches on every machine. It frees about 30 GB.\nI am not sure every cache can be rebuilt quickly, so I would rather ask.",
  asked_by: "claude",
  asked_at: NOW - MINUTE,
  version: 3,
  kind: null,
  target: null,
  can_always: false,
};

/** One long exact step: it wraps on a phone and is never cut short. */
export const migrate: ApprovalView = {
  project: "site",
  id: "t-44",
  title: "Change the orders table",
  parts: {
    what: "psql postgres://app@db.internal:5432/shop --single-transaction --file=migrations/2026-12-20_add_delivery_window_to_orders_and_backfill_from_shipments.sql",
    why: "Orders need a delivery window before the checkout change can ship.",
    undo: "Run migrations/2026-12-20_add_delivery_window_to_orders.down.sql, which drops the new column.",
  },
  description:
    "What: psql postgres://app@db.internal:5432/shop --single-transaction --file=migrations/2026-12-20_add_delivery_window_to_orders_and_backfill_from_shipments.sql\nWhy: Orders need a delivery window before the checkout change can ship.\nUndo: Run migrations/2026-12-20_add_delivery_window_to_orders.down.sql, which drops the new column.",
  asked_by: "ai",
  asked_at: NOW - 2 * MINUTE,
  version: 3,
  kind: "migrate",
  target: "shop",
  can_always: false,
};

export const tests: StandingView = {
  project: "site",
  id: "st-1a2b3c4d",
  kind: "test",
  target: null,
  what: "npm test",
  granted_by: "alex",
  granted_at: NOW - 3 * DAY,
  expires_at: NOW + 27 * DAY,
};

export const reload: StandingView = {
  project: "dabo",
  id: "st-5e6f7a8b",
  kind: "reload",
  target: "lab",
  what: "sudo systemctl reload caddy",
  granted_by: "alex",
  granted_at: NOW - 29 * DAY,
  expires_at: NOW + 5 * 60 * MINUTE,
};

export const build: SuggestionView = { project: "site", kind: "build", target: null, what: "npm run build", approved: 6 };

/** The same exact step as `restart`, which waits now: its card says so. */
export const restartAgain: SuggestionView = { project: "dabo", kind: "restart", target: "lab", what: "sudo systemctl restart nginx", approved: 4 };

/** Three wait, oldest first; two steps approved ahead of time; two worth approving ahead of time. */
export const full: ApprovalsAnswer = {
  waiting: [restart, deploy, cleanUp],
  standing: [tests, reload],
  suggestions: [build, restartAgain],
  server_now: NOW,
};

/** `full` after the restart was approved (agenticff_approval_decide). */
export const afterRestart: ApprovalsAnswer = { ...full, waiting: [deploy, cleanUp], suggestions: [build] };

/** `full` after the deploy was approved always: it waits no more and runs ahead of time from now on. */
export const afterDeployAlways: ApprovalsAnswer = {
  ...full,
  waiting: [restart, cleanUp],
  standing: [
    tests,
    reload,
    { project: "site", id: "st-9c0d1e2f", kind: "deploy", target: "production", what: "git push production main", granted_by: "alex", granted_at: NOW, expires_at: NOW + 30 * DAY },
  ],
};

/** `full` after the tests on site were stopped (agenticff_standing_revoke). */
export const afterStop: ApprovalsAnswer = { ...full, standing: [reload] };

/** `full` read again after the agent changed what the restart will do. */
export const restartChanged: ApprovalsAnswer = {
  ...full,
  waiting: [
    {
      ...restart,
      parts: {
        what: "sudo systemctl restart nginx postgresql",
        why: "The new certificate takes effect only after a restart.",
        undo: "Nothing to undo: the server is back by itself within seconds.",
      },
      description:
        "What: sudo systemctl restart nginx postgresql\nWhy: The new certificate takes effect only after a restart.\nUndo: Nothing to undo: the server is back by itself within seconds.",
    },
    deploy,
    cleanUp,
  ],
};

/** A long exact step beside the others. */
export const withLongStep: ApprovalsAnswer = { ...full, waiting: [restart, migrate, deploy] };

/** Nothing waits, and nothing is approved ahead of time. */
export const nothing: ApprovalsAnswer = { waiting: [], standing: [], suggestions: [], server_now: NOW };

/** Nothing waits; two steps run ahead of time. */
export const nothingWaits: ApprovalsAnswer = { ...nothing, standing: [tests, reload], suggestions: [build] };
