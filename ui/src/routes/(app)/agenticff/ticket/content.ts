// Every word one ticket's page (/agenticff/ticket?project=…&id=…) shows (ui.md U8): plain, the
// person's, no product name. The ticket, its notes and what happened to it are the hub's
// (agenticff_ticket_get, _note, _change); these are the words around them. Times are milliseconds
// on the hub's clock.

import type { ChangeTo, NoteKind } from "./state.ts";

/** "just now", "12 s ago", "4 min ago", "3 h ago", "2 d ago": how long before `now` a time was. */
function ago(at: number, now: number): string {
  const seconds = Math.max(0, Math.round((now - at) / 1000));
  if (seconds < 5) return "just now";
  if (seconds < 60) return `${seconds} s ago`;
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours} h ago`;
  return `${Math.floor(hours / 24)} d ago`;
}

const query = (fields: Record<string, string | undefined>) =>
  Object.entries(fields)
    .filter((entry): entry is [string, string] => entry[1] !== undefined)
    .map(([key, value]) => `${key}=${encodeURIComponent(value)}`)
    .join("&");

/** A name the board gives in code (`in_progress`, `discovered-from`) as words, when no words are kept for it. */
const spoken = (name: string) => {
  const text = name.replace(/[_-]+/g, " ").trim();
  return text.charAt(0).toUpperCase() + text.slice(1);
};

export const content = {
  title: "Ticket",
  titleOf: (id: string, title: string) => `#${id} ${title}`,
  back: "Board",
  loading: "Reading the ticket…",
  refusedTitle: "This ticket could not be read",
  retry: "Try again",
  signIn: "Sign in",
  ago,
  exact: (at: number) => new Date(at).toLocaleString(),
  iso: (at: number) => new Date(at).toISOString(),
  spoken,
  ticketId: (id: string) => `#${id}`,
  missing: {
    title: "Which ticket?",
    body: "This address does not name a board and a ticket. Open one from a board.",
    action: "Your projects",
  },
  /** The board's state names, in words; another name is spoken as it is. */
  states: { open: "Open", in_progress: "In progress", blocked: "Blocked", closed: "Done", done: "Done", cancelled: "Cancelled" } as Record<string, string>,
  kinds: { task: "Task", bug: "Bug", approval: "Approval", feature: "Feature", chore: "Chore", epic: "Epic" } as Record<string, string>,
  priority: (n: number) => (n === 0 ? "P0, the most urgent" : `P${n}`),
  facts: {
    label: "About this ticket",
    state: "State",
    priority: "Priority",
    kind: "Kind",
    holder: "Held by",
    nobody: "Nobody",
    assignee: "Assigned to",
    anchor: "Where it runs",
    created: "Created",
    createdBy: (who: string, when: string) => `by ${who}, ${when}`,
    seen: "Seen",
    seenTimes: (n: number) => `${n} times`,
    parent: "Part of",
    live: (when: string) => `last heartbeat ${when}`,
    silent: "no heartbeat yet",
    lapsed: (when: string | undefined) => (when ? `stopped answering; last heard ${when}` : "stopped answering"),
  },
  actions: {
    label: "What you can do",
    assign_me: "Assign to me",
    unassign: "Unassign",
    close: "Close",
    reopen: "Reopen",
    undo_close: (seconds: number) => `Undo (${seconds} s)`,
    closed: "Closed.",
    closedBody: "It is done and off the board's open list. Changed your mind? Undo it while you can.",
    readOnly: "You can read this ticket, not change it.",
  },
  /** Each change's button, the undo counting down its seconds. */
  change: (to: ChangeTo, seconds: number): string => {
    const words = content.actions;
    return to === "undo_close" ? words.undo_close(seconds) : words[to];
  },
  conflict: {
    title: "It changed while you were looking",
    body: "This is the ticket as it is now. If you still want that, do it again.",
  },
  failed: {
    change: "Nothing changed",
    note: "Your note was not sent",
  },
  approval: {
    title: "What it asks for",
    what: "What",
    why: "Why",
    undo: "How to undo it",
    answer: "Answer it in approvals",
  },
  description: {
    title: "Description",
    none: "No description.",
  },
  links: {
    title: "Linked tickets",
    dependsOn: "Waits on",
    dependents: "Waiting on this",
    children: "Parts of it",
    /** How a link is joined, when it is not the plain wait or part its group says. */
    kinds: { related: "related", "discovered-from": "found while working on it", duplicates: "the same as this", supersedes: "replaced by this" } as Record<string, string>,
  },
  notes: {
    title: "Notes",
    label: "Notes, oldest first",
    count: (n: number) => (n === 1 ? "1 note" : `${n} notes`),
    to: (who: string) => `→ ${who}`,
    kinds: { note: "Note", question: "Question", handoff: "Handoff", decision: "Decision", review: "Review", progress: "Progress" } as Record<string, string>,
    empty: "No notes yet. Write the first one below: every agent on it reads it on its next step.",
  },
  composer: {
    title: "Write a note",
    kind: "Kind",
    kinds: { note: "Note", question: "Question", handoff: "Handoff", decision: "Decision", review: "Review" } satisfies Record<NoteKind, string>,
    kindHint: "A question waits for an answer; a handoff passes the work on; a decision is kept as one.",
    to: "For (optional)",
    toHint: "An agent's or a person's name, such as claude. Leave it empty for everyone on it.",
    body: "Your note",
    bodyHint: "Plain words; line breaks are kept.",
    bodyMissing: "Write something to send.",
    send: "Send",
    sent: "Sent.",
  },
  events: {
    title: "What happened",
    count: (n: number) => (n === 1 ? "1 event" : `${n} events`),
    label: "What happened, newest first",
    /** What an action of the board's means, in the person's words; another is spoken as it is. */
    actions: {
      create: "created it",
      created: "created it",
      claim: "took it",
      heartbeat: "checked in",
      release: "let it go",
      complete: "finished it",
      close: "closed it",
      undo_close: "undid the close",
      reopen: "reopened it",
      note: "left a note",
      handoff: "handed it on",
      assign: "assigned it",
      unassign: "unassigned it",
      update: "changed it",
      block: "made it wait",
      unblock: "let it go on",
      lease_expired: "stopped answering",
    } as Record<string, string>,
    line: (actor: string, action: string) => `${actor} ${action}`,
    none: "Nothing has happened to it yet.",
  },
  /** Titles over the hub's own message, by refusal code (agenticff_ticket_get, _note, _change, and `call`'s own). */
  refusals: {
    not_found: "This hub keeps no boards of its own",
    not_from_this_hub: "Open this from the hub's own page",
    sign_in_required: "Sign in to see this ticket",
    not_permitted: "You may read this ticket, not change it",
    invalid_request: "The hub could not take that as it was written",
    unknown_board: "There is no such board",
    unknown_ticket: "There is no such ticket on this board",
    version_conflict: "It changed while you were looking",
    undo_too_late: "Too late to undo: open it again instead",
    held: "An agent is working on it right now",
    issuer_unavailable: "The hub could not answer just now",
    hub_unreachable: "The hub could not be reached",
    answer_unreadable: "The hub's answer could not be read",
  } as Record<string, string>,
  paths: {
    projects: "/agenticff",
    approvals: "/agenticff/approvals",
    signIn: (back: string) => `/auth/login?return_to=${encodeURIComponent(back)}`,
    board: (project: string) => `/agenticff/board?${query({ project })}`,
    ticket: (project: string, id: string) => `/agenticff/ticket?${query({ project, id })}`,
  },
};
