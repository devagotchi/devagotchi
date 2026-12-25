// One board's states: reading, no board named in the address, refused, or shown with the hub's
// answer (agenticff_board_get): its tickets, open first by priority, then the most recently closed.
// Each ticket falls in one of the board's states as the hub counts them (BoardSummary): done once
// closed; working while someone holds it; blocked while it waits on another; otherwise ready.

import type { ApiError } from "../../../../api/call.ts";
import type { BoardAnswer, TicketCard } from "../../../../api/generated/agenticff.ts";
import type { HeartbeatState } from "#coldlight/primitives/Heartbeat/Heartbeat.variants.ts";

export type BoardState =
  | { kind: "loading" }
  | { kind: "missing" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: BoardAnswer };

/** The board's states, as its chips show them, "all" first. */
export const BUCKETS = ["all", "working", "ready", "blocked", "done"] as const;
export type Bucket = (typeof BUCKETS)[number];

export const isBucket = (value: string | null | undefined): value is Bucket => BUCKETS.includes(value as Bucket);

/** The one state a ticket is in. */
export function bucketOf(card: TicketCard): Exclude<Bucket, "all"> {
  if (card.closed_at !== null) return "done";
  if (card.holder !== null) return "working";
  if (card.blocked_by.length > 0 || card.state === "blocked") return "blocked";
  return "ready";
}

/** Whether a ticket matches what the person typed: its number (with or without #), its title or a label. */
export function matches(card: TicketCard, search: string): boolean {
  const text = search.trim().toLowerCase().replace(/^#/, "");
  if (text === "") return true;
  return [card.id, card.title, ...card.labels].some((field) => field.toLowerCase().includes(text));
}

/** Whether a ticket is one the person holds, when they asked for only theirs (`you` is who the
 *  board names them, from the hub's answer). */
export const heldBy = (card: TicketCard, you: string | undefined) => you === undefined || card.holder === you;

/** The tickets in a state that match the search (and are the person's, when `you` is given), in the hub's order. */
export const ticketsIn = (cards: TicketCard[], bucket: Bucket, search: string, you?: string) =>
  cards.filter((card) => (bucket === "all" || bucketOf(card) === bucket) && matches(card, search) && heldBy(card, you));

/** How many tickets that match the search (and are the person's, when `you` is given) each state holds. */
export function countsOf(cards: TicketCard[], search: string, you?: string): Record<Bucket, number> {
  const counts = Object.fromEntries(BUCKETS.map((bucket) => [bucket, 0])) as Record<Bucket, number>;
  for (const card of cards) {
    if (!matches(card, search) || !heldBy(card, you)) continue;
    counts.all += 1;
    counts[bucketOf(card)] += 1;
  }
  return counts;
}

/** How the hub last heard from a ticket's holder. */
export const freshnessOf = (card: Pick<TicketCard, "heartbeat_at" | "lease_expired">): HeartbeatState =>
  card.lease_expired ? "lapsed" : card.heartbeat_at === null ? "silent" : "live";

/** A priority as a badge's tone: the most urgent stand out. */
export const priorityTone = (priority: number) => (priority === 0 ? "danger" : priority === 1 ? "warning" : "neutral");

/** Each state as a badge's tone. */
export const bucketTone = { working: "accent", ready: "neutral", blocked: "warning", done: "success" } as const;
