// Every word the approvals page shows (ui.md U8): plain, the person's, no product name (the hub's
// site names it). The requests, the steps and who asked are the hub's (agenticff_approvals_list);
// what a refusal says is the hub's own message, and these are the titles above it.

const relative = new Intl.RelativeTimeFormat("en", { numeric: "auto" });
const exactly = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short" });

/** "4 minutes ago", "in 27 days", "just now": `at` against `now`, both milliseconds on the hub's
 *  clock. Days up to a month, since a step approved ahead of time lasts about that long. */
function when(at: number, now: number): string {
  const seconds = Math.round((at - now) / 1000);
  if (Math.abs(seconds) < 60) return seconds <= 0 ? "just now" : "in a moment";
  const steps: Array<[Intl.RelativeTimeFormatUnit, number]> = [
    ["second", 60],
    ["minute", 60],
    ["hour", 24],
    ["day", 30.44],
    ["month", 12],
  ];
  let value = seconds;
  for (const [unit, size] of steps) {
    if (Math.abs(value) < size) return relative.format(Math.round(value), unit);
    value /= size;
  }
  return relative.format(Math.round(value), "year");
}

/** The exact time, for a hover and a screen reader beside the relative one. */
const exact = (at: number) => exactly.format(new Date(at));

const times = (n: number) => (n === 1 ? "once" : n === 2 ? "twice" : `${n} times`);

/** "restart on lab", or "restart": the kind of step and its one target. */
const kindOf = (kind: string, target: string | null) => (target ? `${kind} on ${target}` : kind);

export const content = {
  title: "Approvals",
  intro: "What your agents wait on before they go on, from every board. Your answer reaches the agent at once, from here or from the notification on your phone.",
  loading: "Reading what waits for your yes or no…",
  retry: "Try again",
  refusedTitle: "Your approvals could not be read",
  stale: "Not up to date: the last reading failed, so this is what was read before it. Trying again.",
  when,
  exact,
  waiting: {
    heading: "Waiting for you",
    count: (n: number) => (n === 1 ? "1 step waits for your yes or no" : `${n} steps wait for your yes or no`),
    list: "Steps waiting for your answer",
    gone: {
      title: "That request no longer waits",
      body: "It was answered somewhere else, or the agent took it back. Everything still waiting is below.",
    },
  },
  empty: {
    title: "Nothing waits for you",
    body: "When an agent needs your yes or no before a step, it asks here and on your phone, and goes on with everything else while it waits.",
    action: "Get asked on your phone",
    path: "/notify",
  },
  card: {
    asks: (who: string) => (who === "ai" ? "Your AI asks" : `${who} asks`),
    board: (project: string) => `Board ${project}`,
    asked: (at: number, now: number) => `asked ${when(at, now)}`,
    kind: kindOf,
    what: "What it will do",
    why: "Why",
    undo: "How to undo it",
    whole: "What it asks",
    approve: "Approve",
    deny: "Deny",
    keeps: (n: number) => `You approved this ${times(n)} in 30 days and never denied it.`,
    changed: {
      title: "This request changed since you first saw it",
      body: "The agent changed what it asks. Read it again before you answer.",
      action: "I read it again",
    },
  },
  always: {
    open: "Approve always on this board",
    title: "Approve now, and every time after",
    body: (project: string) =>
      `From now on this exact step runs on board ${project} without asking you: only this step, word for word, and only on this board. It holds until you stop it under Approved ahead of time, and ends by itself when its time is up.`,
    confirm: "Approve always",
    cancel: "Not now",
  },
  decided: {
    approve: "Approved: the agent goes on",
    deny: "Denied: the agent will not do it",
    always: "Approved always: this step no longer asks you on this board",
  },
  notDecided: "Not decided",
  ahead: {
    heading: "Approved ahead of time",
    intro: "Exact steps that run without asking you, board by board. Stopping one is safe: the agent asks you again the next time.",
    none: "Nothing is approved ahead of time: every step asks you first.",
    board: (project: string) => `Board ${project}`,
    list: (project: string) => `Approved ahead of time on board ${project}`,
    kind: kindOf,
    granted: (at: number, now: number, by: string) => `Approved ${when(at, now)} by ${by}`,
    ends: (at: number, now: number) => `ends ${when(at, now)}`,
    stop: "Stop",
    stopped: "Stopped: the agent asks you again the next time",
    notStopped: "Not stopped",
    worth: {
      heading: "Worth approving ahead of time",
      body: "You keep approving these and never deny them. The next time one asks, choose Approve always on this board, and it runs without asking you.",
      list: (project: string) => `Worth approving ahead of time on board ${project}`,
      kept: (n: number) => `You approved this ${times(n)} in 30 days and never denied it.`,
    },
  },
  /** Titles over the hub's own message, by refusal code: every code the three endpoints declare,
   *  and the two the client gives when the hub did not answer. */
  refusals: {
    not_found: "This hub keeps no accounts of its own",
    not_from_this_hub: "Open this from the hub's own page",
    sign_in_required: "Sign in first",
    issuer_unavailable: "The hub could not answer just now",
    not_permitted: "Only the person answers this",
    invalid_request: "The hub could not read what this page sent",
    unknown_board: "That board is not one of yours",
    unknown_ticket: "That request is not on this board",
    already_decided: "Someone answered this already",
    version_conflict: "It changed since you read it: read it again",
    cannot_always: "This one cannot be approved ahead of time",
    unknown_standing: "That step was already stopped",
    early_access: "Your account waits to be let in",
    hub_unreachable: "The hub could not be reached",
    answer_unreadable: "The hub's answer could not be read",
  } as Record<string, string>,
  /** The words of the button that does what a refusal's `next` says, by refusal code. */
  next: {
    sign_in_required: "Sign in",
  } as Record<string, string>,
  nextAction: "Show me what to do",
} as const;
