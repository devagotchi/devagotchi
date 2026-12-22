// Cloud Admin › Settings › Domains: its states (reading, refused, or shown, with a change being
// sent, what the last one recorded, or why it was refused), and the order and choices it shows.

import type { ApiError } from "../../../../../api/call.ts";
import type { HostAdd, HostView, HostsAnswer } from "../../../../../api/generated/hosts.ts";

export type DomainsScreenState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: HostsAnswer;
      /** What is being sent: `add`, or the name being checked or removed. Every control waits. */
      busy?: { action: "add" | "check" | "remove"; name: string };
      /** What the last change recorded, in the hub's words. */
      recorded?: string;
      /** Why the last change was refused. */
      error?: ApiError;
    };

/** The parts a name may be given, in the hub's order, after "every part under its path". */
export const PARTS = ["site", "app", "auth", "mcp", "api", "ops"] as const;

/** What the add form sends: the name as typed, and its part unless it serves every part. */
export function addOf(name: string, part: string): HostAdd {
  return { name: name.trim(), part: part === "" ? null : part };
}

/** Whether a name may be taken off the list here: added in Cloud Admin, and not this page's. */
export const removable = (name: HostView) => name.source === "admin" && !name.here;

/** Whether a name holds a part and is proven, so that part's visitors are sent to it. */
export const receives = (name: HostView) => name.part !== null && name.proven;

/** How many parts have a proven name of their own. */
export const provenParts = (answer: HostsAnswer) => answer.parts.filter((part) => part.name !== null && part.proven).length;
