// One ticket's states: reading, no ticket named in the address, refused, or shown with the hub's
// answer (agenticff_ticket_get): the ticket, its notes oldest first, what happened to it newest
// first, the tickets linked to it, whether this person may change it, and until when a close just
// made may be undone. What the person may do now is derived here from that answer, never decided.

import type { ApiError } from "../../../../api/call.ts";
import type { NoteAdd, TicketAnswer, TicketCard } from "../../../../api/generated/agenticff.ts";
import type { HeartbeatState } from "#coldlight/primitives/Heartbeat/Heartbeat.variants.ts";

export type TicketState =
  | { kind: "loading" }
  | { kind: "missing" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: TicketAnswer };

/** A change the person makes (agenticff_ticket_change's `to`). */
export type ChangeTo = "close" | "undo_close" | "reopen" | "assign_me" | "unassign";

/** The kinds of note a person writes (agenticff_ticket_note's `kind`). */
export const NOTE_KINDS = ["note", "question", "handoff", "decision", "review"] as const;
export type NoteKind = (typeof NOTE_KINDS)[number];

/** A note as the person writes it. */
export interface NoteDraft {
  /** One of NOTE_KINDS, as the picker holds it. */
  kind: string;
  /** Whom it is for; empty for everyone on it. */
  to: string;
  body: string;
}

/** What the last change or note came to, when it did not simply land: refused with the hub's
 *  words, or met a newer version, which is now shown. */
export type Outcome = { kind: "refused"; doing: "note" | "change"; error: ApiError } | { kind: "conflict" };

/** What is under way: a change, or a note being sent. */
export type Busy = ChangeTo | "note" | undefined;

export const isClosed = (answer: TicketAnswer) => answer.ticket.card.closed_at !== null;

/** Whole seconds left to undo a close just made, on the hub's clock; 0 when there is none. */
export const undoLeft = (answer: TicketAnswer, now: number) =>
  answer.undo_until === null ? 0 : Math.max(0, Math.ceil((answer.undo_until - now) / 1000));

/** What the person may do now: nothing unless the hub says they may change it; on an open ticket,
 *  take it on (or give it back) and close it; on one closed, undo that close while the hub allows,
 *  else reopen it. */
export function actionsOf(answer: TicketAnswer, now: number): ChangeTo[] {
  if (!answer.can_change) return [];
  if (isClosed(answer)) return undoLeft(answer, now) > 0 ? ["undo_close"] : ["reopen"];
  return [answer.ticket.assignee === null ? "assign_me" : "unassign", "close"];
}

/** How the hub last heard from a ticket's holder. */
export const freshnessOf = (card: Pick<TicketCard, "heartbeat_at" | "lease_expired">): HeartbeatState =>
  card.lease_expired ? "lapsed" : card.heartbeat_at === null ? "silent" : "live";

/** The note the hub is sent: the person's words trimmed, for one principal or (none named) everyone. */
export function noteOf(project: string, id: string, draft: NoteDraft): NoteAdd {
  const to = draft.to.trim();
  return { project, id, kind: draft.kind, body: draft.body.trim(), to: to === "" ? null : to };
}

/** A state as a badge's tone. */
export const stateTone = (answer: TicketAnswer) =>
  isClosed(answer) ? "success" : answer.ticket.card.holder !== null ? "accent" : answer.ticket.card.blocked_by.length > 0 ? "warning" : "neutral";

/** A note's kind as a badge's tone: what waits on someone stands out. */
export const noteTone = (kind: string) =>
  kind === "question" ? "pending" : kind === "handoff" ? "accent" : kind === "decision" ? "success" : kind === "review" ? "warning" : "neutral";

/** A linked ticket's state as a badge's tone. */
export const linkTone = (state: string) => (state === "closed" || state === "done" ? "success" : state === "blocked" ? "warning" : state === "in_progress" ? "accent" : "neutral");
