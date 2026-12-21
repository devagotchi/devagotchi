// The projects overview's states: reading, refused, or shown with the hub's answer
// (agenticff_boards_list): every board the person works on, with the agents at work on each and
// the approvals that wait for them. What the screen puts first is derived here from that answer.

import type { ApiError } from "../../../api/call.ts";
import type { AgentAtWork, BoardsAnswer, BoardSummary } from "../../../api/generated/agenticff.ts";
import type { HeartbeatState } from "#coldlight/primitives/Heartbeat/Heartbeat.variants.ts";

export type ProjectsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: BoardsAnswer };

/** How many approvals wait for the person, on every board. */
export const waitingOf = (answer: BoardsAnswer) => answer.boards.reduce((sum, board) => sum + board.waiting_on_you, 0);

/** One agent at work, with the board it works on. */
export interface AgentRow {
  board: BoardSummary;
  agent: AgentAtWork;
}

/** How the hub last heard from an agent: its lease lapsed, it has not beaten yet, or it answers. */
export const freshnessOf = (agent: Pick<AgentAtWork, "heartbeat_at" | "lease_expired">): HeartbeatState =>
  agent.lease_expired ? "lapsed" : agent.heartbeat_at === null ? "silent" : "live";

/** Every agent at work across the boards: those that stopped answering first (they need a look),
 *  then the most recently heard from. */
export function agentsOf(answer: BoardsAnswer): AgentRow[] {
  const rows = answer.boards.flatMap((board) => board.agents.map((agent) => ({ board, agent })));
  return rows.sort(
    (a, b) =>
      Number(b.agent.lease_expired) - Number(a.agent.lease_expired) ||
      (b.agent.heartbeat_at ?? -Infinity) - (a.agent.heartbeat_at ?? -Infinity),
  );
}
