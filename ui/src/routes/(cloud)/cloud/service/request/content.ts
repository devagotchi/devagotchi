// Every word Service › A request shows (ui.md U8). The trace is the engine's
// (`observe_request_get`); these are the words around it. `refusals` is checked against the codes
// the endpoint declares.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);

export const content = {
  title: "A request",
  summary: "One request's way through the service: every step it took, and what it logged.",
  how: "How this works",
  help: "Give a request id (the x-request-id the hub answered with, or one from Errors). The hub keeps every failed or slow request, every request of an account with advanced diagnostics on, every request while the whole hub is at debug, and a sample of the rest, for 3 days. Arguments, statements and anything typed are never kept; the log lines are scrubbed as the log is.",
  search: { label: "Request id", hint: "Letters, digits and dashes: r-9f2c41aa08be71d3, or 32 hex digits.", find: "Open" },
  ask: {
    title: "Which request?",
    body: "Paste a request id, or open one from Errors.",
    errors: "Go to Errors",
  },
  loading: "Reading the request…",
  refusedTitle: "The request could not be read",
  summaryLine: (method: string, route: string, status: number, took: string) => `${method} ${route} answered ${status} in ${took}`,
  noRoute: "a path no route matched",
  facts: { when: "When", took: "Took", status: "Answered", kept: "Kept because", account: "Account", steps: "Steps" },
  keptBecause: {
    error: "It was refused or failed",
    slow: "It took a second or more",
    sampled: "It fell in the sample",
    advanced: "Its account has advanced diagnostics on",
    debug: "The whole hub was at debug",
  } as Record<string, string>,
  noAccount: "Nobody signed in",
  waterfall: {
    title: "Step by step",
    words: {
      step: "Step",
      start: "Started",
      took: "Took",
      whole: "A hatched bar is a hop to another process, timed there as a whole: drawn centred in the step around it.",
      empty: "Nothing was recorded inside this request.",
      kinds: { request: "The request", tool: "AI tool call", query: "Database query", outside: "Outside service", hop: "Hop", span: "Step" },
    },
  },
  lines: {
    title: "What it logged",
    none: "It logged nothing at this level. Turn advanced diagnostics on for its account to see every line, at debug.",
    at: (ms: string) => `+${ms}`,
    levels: { error: "Error", warn: "Warning", info: "Info", debug: "Debug", trace: "Trace" } as Record<string, string>,
  },
  dropped: (count: number) => `${n(count)} steps and lines past the most a trace keeps (400 each) were left out.`,
  kept: (hours: number) => `Traces are kept ${n(hours)} hours.`,
  time: (rfc3339: string) => rfc3339.replace(/^(\d{4}-\d\d-\d\d)T(\d\d:\d\d(?::\d\d)?)(?:\.\d+)?Z$/, "$1 $2 UTC"),
  paths: { errors: "/cloud/service/errors" },
  refusals: {
    not_found: "Only the people who run this hub read its requests",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include the service's requests",
    not_available: "Requests' traces are not available on this hub yet",
    invalid_request: "That is not a request id",
    request_not_kept: "No request with this id is kept",
    issuer_unavailable: "The hub could not reach its store",
  } as Record<string, string>,
};
