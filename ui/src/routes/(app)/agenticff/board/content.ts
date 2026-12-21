// Every word one board's page (/agenticff/board?project=…) shows (ui.md U8): plain, the person's,
// no product name. The tickets, their holders and their states are the hub's (agenticff_board_get);
// these are the words around them. Times are milliseconds on the hub's clock.

import type { Bucket } from "./state.ts";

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

const ticketId = (id: string) => `#${id}`;

/** A list of ticket numbers in words: "#a", "#a and #b", "#a, #b and #c". */
const ids = (list: string[]) => {
  const marked = list.map(ticketId);
  return marked.length <= 1 ? (marked[0] ?? "") : `${marked.slice(0, -1).join(", ")} and ${marked.at(-1)}`;
};

export const content = {
  title: "Board",
  titleOf: (name: string) => `${name}: board`,
  back: "Projects",
  loading: "Reading the board…",
  refusedTitle: "This board could not be read",
  retry: "Try again",
  signIn: "Sign in",
  live: "Live",
  updated: (when: string) => `Updated ${when}`,
  ago,
  exact: (at: number) => new Date(at).toLocaleString(),
  iso: (at: number) => new Date(at).toISOString(),
  ticketId,
  missing: {
    title: "Which board?",
    body: "This address names no board. Open one from your projects.",
    action: "Your projects",
  },
  waiting: {
    title: (n: number) => (n === 1 ? "1 approval waits for you on this board" : `${n} approvals wait for you on this board`),
    body: "An agent stopped before a step only you can allow.",
    action: "Review approvals",
  },
  mine: {
    label: "Held by me",
    hint: "Only the tickets you are working on yourself.",
  },
  search: {
    label: "Find a ticket",
    hint: "By its number, its title or a label.",
    clear: "Clear the search",
    nothing: (text: string) => `No ticket here matches “${text}”.`,
  },
  buckets: {
    label: "Tickets by state",
    names: { all: "All", working: "Working", ready: "Ready", blocked: "Blocked", done: "Done" } satisfies Record<Bucket, string>,
    tab: (name: string, count: number) => `${name} ${count}`,
    list: (name: string) => `${name} tickets`,
    empty: {
      all: "No tickets on this board yet. Ask your agent to plan the work: each piece becomes a ticket here.",
      working: "Nobody is working on a ticket right now.",
      ready: "Nothing is ready to pick up.",
      blocked: "Nothing is waiting on another ticket.",
      done: "Nothing is done yet.",
    } satisfies Record<Bucket, string>,
  },
  card: {
    priority: (n: number) => `P${n}`,
    priorityLabel: (n: number) => (n === 0 ? "Priority 0, the most urgent" : `Priority ${n}`),
    kinds: { bug: "Bug", approval: "Approval", task: "Task", feature: "Feature", chore: "Chore", epic: "Epic" } as Record<string, string>,
    seen: (n: number) => `Seen ${n} times`,
    blockedBy: (list: string[]) => `Waits on ${ids(list)}`,
    live: (when: string) => `last heartbeat ${when}`,
    silent: "no heartbeat yet",
    lapsed: (when: string | undefined) => (when ? `stopped answering; last heard ${when}` : "stopped answering"),
    closed: (when: string) => `Done ${when}`,
    changed: (when: string) => `Changed ${when}`,
  },
  /** Titles over the hub's own message, by refusal code (agenticff_board_get, and `call`'s own). */
  refusals: {
    not_found: "This hub keeps no boards of its own",
    not_from_this_hub: "Open this from the hub's own page",
    sign_in_required: "Sign in to see this board",
    unknown_board: "There is no such board",
    issuer_unavailable: "The hub could not answer just now",
    hub_unreachable: "The hub could not be reached",
    answer_unreadable: "The hub's answer could not be read",
  } as Record<string, string>,
  paths: {
    projects: "/agenticff",
    approvals: "/agenticff/approvals",
    signIn: (back: string) => `/auth/login?return_to=${encodeURIComponent(back)}`,
    /** This board, showing one state's tickets (`state`) and what the search holds (`q`). */
    board: (project: string, state?: string, q?: string) => `/agenticff/board?${query({ project, state, q })}`,
    ticket: (project: string, id: string) => `/agenticff/ticket?${query({ project, id })}`,
  },
};
