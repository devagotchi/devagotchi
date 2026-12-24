// Cloud Admin › Settings › Database: its two reads' states (reading, refused, or shown with the
// engine's answer), each on its own so the vault's read never holds the database's, and the few
// rules the page draws by: how full the server's connections are, where each history stands
// against this build, and the secrets in the order the hub gave them.

import type { ApiError } from "../../../../../api/call.ts";
import type { DatabaseAnswer, History, VaultAnswer, Wanted } from "../../../../../api/generated/database.ts";

export type DatabaseState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: DatabaseAnswer };

export type VaultState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: VaultAnswer };

/** pgvector as the hub keeps it in its database, when it does. */
export const vectorOf = (answer: DatabaseAnswer): Wanted | undefined => answer.wanted.find((wanted) => wanted.name === "vector");

/** The server's connections are close to its limit: four in five of those anyone may use. */
export function crowded(answer: DatabaseAnswer): boolean {
  const usable = answer.connections.limit - answer.connections.reserved;
  return usable > 0 && answer.connections.in_use * 5 >= usable * 4;
}

/** Where a history stands against the changes this build carries. */
export function standing(history: History): "up_to_date" | "ahead" | "behind" {
  const newest = history.newest ?? 0;
  const known = history.known ?? 0;
  if (newest > known) return "ahead";
  return newest < known ? "behind" : "up_to_date";
}
