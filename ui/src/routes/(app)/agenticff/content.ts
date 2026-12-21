// Every word the projects overview (/agenticff) shows (ui.md U8): plain, the person's, no product
// name. The boards, tickets and agents are the hub's (agenticff_boards_list); these are the words
// around them. Times are milliseconds on the hub's clock.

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

/** The exact moment, for a time's hover and its `datetime`. */
const exact = (at: number) => new Date(at).toLocaleString();
const iso = (at: number) => new Date(at).toISOString();

const query = (fields: Record<string, string | undefined>) =>
  Object.entries(fields)
    .filter((entry): entry is [string, string] => entry[1] !== undefined)
    .map(([key, value]) => `${key}=${encodeURIComponent(value)}`)
    .join("&");

export const content = {
  title: "Projects",
  intro: "Your boards, the agents working on them, and what waits for you.",
  loading: "Reading your boards…",
  refusedTitle: "Your boards could not be read",
  retry: "Try again",
  signIn: "Sign in",
  live: "Live",
  updated: (when: string) => `Updated ${when}`,
  ago,
  exact,
  iso,
  ticketId: (id: string) => `#${id}`,
  waiting: {
    title: (n: number) => (n === 1 ? "1 approval waits for you" : `${n} approvals wait for you`),
    body: "Your agents stopped before a step only you can allow. They carry on once you answer.",
    action: "Review approvals",
    none: "Nothing waits for you. When an agent needs your yes, it shows here first.",
  },
  agents: {
    title: "Agents at work",
    label: "Agents at work on every board",
    onBoard: (board: string) => `on ${board}`,
    live: (when: string) => `last heartbeat ${when}`,
    silent: "no heartbeat yet",
    lapsed: (when: string | undefined) =>
      when ? `stopped answering ${when}; its ticket goes back to ready` : "stopped answering; its ticket goes back to ready",
    empty: "No agent is working right now. When one picks up a ticket, it shows here with how recently it was heard from.",
  },
  boards: {
    title: "Boards",
    label: "Your boards",
    open: "Open",
    working: "Working",
    blocked: "Blocked",
    ready: "Ready",
    doneToday: "Done today",
    figures: (board: string) => `${board} at a glance`,
    waiting: (n: number) => `${n} waiting for you`,
    openBoard: (board: string) => `Open ${board}`,
  },
  empty: {
    title: "No boards yet",
    body: "A board holds a project's tickets: what to build or fix, who is working on each, and what waits for you. Start a project, and your agents take their work from its board.",
    action: "Start a project",
  },
  /** Titles over the hub's own message, by refusal code (agenticff_boards_list, and `call`'s own). */
  refusals: {
    not_found: "This hub keeps no boards of its own",
    not_from_this_hub: "Open this from the hub's own page",
    sign_in_required: "Sign in to see your boards",
    issuer_unavailable: "The hub could not answer just now",
    hub_unreachable: "The hub could not be reached",
    answer_unreadable: "The hub's answer could not be read",
  } as Record<string, string>,
  paths: {
    approvals: "/agenticff/approvals",
    newProject: "/app/projects/new",
    signIn: "/auth/login?return_to=%2Fagenticff",
    /** One board, optionally showing one state's tickets (the board page's `state`). */
    board: (project: string, state?: string) => `/agenticff/board?${query({ project, state })}`,
    ticket: (project: string, id: string) => `/agenticff/ticket?${query({ project, id })}`,
  },
};
