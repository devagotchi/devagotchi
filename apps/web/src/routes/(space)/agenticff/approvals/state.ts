// The approvals page's states: reading, refused, or shown with the hub's answer
// (agenticff_approvals_list, or the answer a decision or a stop gave back). Also what the page
// remembers between readings: each request as the person first saw it, so one that changed
// since is shown again first and answered only once it is read again; and what happened last
// (a decision, a stop, or the hub's refusal), drawn where the card or the row was.

import type { ApiError } from "../../../../api/call.ts";
import type { ApprovalView, ApprovalsAnswer, StandingView, SuggestionView } from "../../../../api/generated/agenticff.ts";

export type ApprovalsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: ApprovalsAnswer;
      /** Requests that changed since the person first saw them, by key: shown first, and answered only once read again. */
      changed: string[];
      /** The last reading failed: what is shown is the one before it. */
      stale?: ApiError;
    };

/** The person's answer to one request: yes, no, or yes from now on for this exact step on its board. */
export type Choice = "approve" | "deny" | "always";

/** What happened last, drawn in the place of what it happened to. */
export type Outcome =
  | { kind: "decided"; key: string; index: number; project: string; title: string; choice: Choice }
  | { kind: "not-decided"; key: string; index: number; title: string; error: ApiError }
  | { kind: "stopped"; project: string; id: string; what: string }
  | { kind: "not-stopped"; project: string; id: string; what: string; error: ApiError };

/** A request's key and its card's id: `<project>-<id>`, which links (`#<project>-<id>`) point at. */
export const keyOf = (item: { project: string; id: string }) => `${item.project}-${item.id}`;

/** What the person reads of a request: a change to any of it is a change they must see. */
export const signatureOf = (approval: ApprovalView) =>
  JSON.stringify([approval.title, approval.description, approval.kind, approval.target, approval.parts]);

/** Each waiting request as the person first saw it, by key. */
export type Seen = Record<string, string>;

/** `seen` kept for the requests still waiting, and each new one as it is now; a request already
 *  seen keeps how it first looked until the person reads it again. */
export function remember(seen: Seen, answer: ApprovalsAnswer): Seen {
  const kept: Seen = {};
  for (const approval of answer.waiting) {
    const key = keyOf(approval);
    kept[key] = seen[key] ?? signatureOf(approval);
  }
  return kept;
}

/** The requests that changed since the person first saw them. */
export const changedOf = (seen: Seen, answer: ApprovalsAnswer) =>
  answer.waiting.filter((approval) => {
    const before = seen[keyOf(approval)];
    return before !== undefined && before !== signatureOf(approval);
  }).map(keyOf);

/** The person read `key` again: it is seen as it is now. */
export function reread(seen: Seen, answer: ApprovalsAnswer, key: string): Seen {
  const approval = answer.waiting.find((each) => keyOf(each) === key);
  return approval ? { ...seen, [key]: signatureOf(approval) } : seen;
}

/** The cards in the order they are shown: a request that changed since it was seen first, then
 *  the rest as the hub gave them, oldest first. */
export function ordered(waiting: ApprovalView[], changed: string[]): ApprovalView[] {
  const isChanged = (approval: ApprovalView) => changed.includes(keyOf(approval));
  return [...waiting.filter(isChanged), ...waiting.filter((approval) => !isChanged(approval))];
}

/** One place in the list: a card, or what happened to a card that left it. */
export type Placed = { kind: "card"; key: string; approval: ApprovalView } | { kind: "outcome"; key: string; outcome: Outcome };

/** The cards, with the outcome of a decision in the place of the card it took away. An outcome
 *  whose card is still there is drawn inside it instead. */
export function placed(cards: ApprovalView[], outcome: Outcome | undefined): Placed[] {
  const items: Placed[] = cards.map((approval) => ({ kind: "card", key: keyOf(approval), approval }));
  if (outcome && (outcome.kind === "decided" || outcome.kind === "not-decided") && !items.some((item) => item.key === outcome.key)) {
    items.splice(Math.min(outcome.index, items.length), 0, { kind: "outcome", key: `outcome-${outcome.key}`, outcome });
  }
  return items;
}

/** One board's steps approved ahead of time, and those worth approving there. */
export interface Board {
  project: string;
  standing: StandingView[];
  suggestions: SuggestionView[];
}

/** The steps approved ahead of time and the suggestions, board by board, in the order the hub
 *  gave them. */
export function boardsOf(answer: ApprovalsAnswer): Board[] {
  const boards = new Map<string, Board>();
  const board = (project: string) => {
    const found = boards.get(project) ?? { project, standing: [], suggestions: [] };
    boards.set(project, found);
    return found;
  };
  for (const standing of answer.standing) board(standing.project).standing.push(standing);
  for (const suggestion of answer.suggestions) board(suggestion.project).suggestions.push(suggestion);
  return [...boards.values()];
}

/** The suggestion for this exact step on this board, when the person keeps approving it. */
export const suggestionFor = (approval: ApprovalView, suggestions: SuggestionView[]) =>
  approval.parts
    ? suggestions.find(
        (suggestion) =>
          suggestion.project === approval.project &&
          suggestion.kind === approval.kind &&
          suggestion.target === approval.target &&
          suggestion.what === approval.parts?.what,
      )
    : undefined;

/** Whether "approve always" is offered: the hub allows it, and the step reads one way. */
export const offersAlways = (approval: ApprovalView) => approval.can_always && approval.parts !== null;

/** The card a link points at, from the address's `#<project>-<id>`. */
export function linkedOf(hash: string): string | undefined {
  const raw = hash.replace(/^#/, "");
  if (raw === "") return undefined;
  try {
    return decodeURIComponent(raw);
  } catch {
    return raw;
  }
}
