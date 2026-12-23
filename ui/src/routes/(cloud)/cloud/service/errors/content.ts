// Every word Service › Errors shows (ui.md U8). The errors are the engine's (`observe_errors_get`);
// these are the words around them. `refusals` is checked against the codes the endpoint declares.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);
const when = new Intl.DateTimeFormat("en", { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23", timeZone: "UTC" });

export const content = {
  title: "Errors",
  summary: "What was refused or failed, by its code, newest first.",
  how: "How this works",
  help: "Every request the service refused (a 4xx with its code) or failed (a 5xx), and every AI tool call that answered an error, with the request id that finds its trace. Kept 14 days. A customer's request id shows only to whoever may open that customer's requests: their own, the owner, and support while the customer has advanced diagnostics on.",
  loading: "Reading the errors…",
  refusedTitle: "The errors could not be read",
  range: { label: "Range", hours: { 1: "Last hour", 24: "Last day", 168: "Last week" } as Record<number, string> },
  ranges: [1, 24, 168] as const,
  search: {
    label: "Find a request by its id",
    hint: "The x-request-id the hub answered with, or the id in a log line.",
    find: "Find",
    clear: "Show every error",
    found: (id: string, count: number) => (count === 0 ? `No error is kept for ${id}, or it is a customer's you may not open.` : `${n(count)} ${count === 1 ? "error" : "errors"} of request ${id}.`),
  },
  figures: {
    total: "Errors and refusals",
    failures: "The hub's own failures (5xx)",
    refusals: "Refusals and tool errors",
    codes: "Different codes",
  },
  chart: {
    title: "Errors by code over time",
    legend: "Code",
    time: "Time",
    table: "Show the numbers",
    empty: "No error in this range.",
    loading: "Reading the errors",
    summary: (total: number, codes: number) => `${n(total)} errors and refusals, ${n(codes)} different codes.`,
  },
  codes: {
    title: "By code and where",
    caption: "Errors and refusals by code, domain and surface, the most first",
    columns: { code: "Code", where: "Domain", count: "How many" },
    none: "No error in this range.",
  },
  rows: {
    title: "Newest first",
    caption: "Errors and refusals, newest first",
    columns: { at: "When (UTC)", code: "Code", where: "Where", domain: "Domain", status: "Status", request: "Request" },
    withheld: "A customer's",
    open: (id: string) => `Open request ${id}`,
    none: "No error in this range: nothing was refused and nothing failed.",
    withheldNote: (count: number) =>
      `${n(count)} ${count === 1 ? "row is" : "rows are"} a customer's: their request ids show once the customer has advanced diagnostics on (Diagnostics), to staff who help customers.`,
    surfaces: { http: "Page or API", mcp: "AI tool" } as Record<string, string>,
  },
  table: {
    search: "Search the errors",
    searchHint: "By code, route, tool or domain.",
    clear: "Clear the search",
    noMatch: "No error matches the search.",
    results: (shown: number, total: number) => (shown === total ? `${n(total)} errors` : `${n(shown)} of ${n(total)} errors`),
    page: (from: number, to: number, total: number) => `${n(from)} to ${n(to)} of ${n(total)}`,
    pages: "Pages",
    previous: "Previous",
    next: "Next",
    loading: "Reading the errors",
    chips: "Show only",
  },
  chips: { failures: "Failures (5xx)", refusals: "Refusals", tools: "AI tools" },
  /** A time short enough for a table: `Dec 23, 17:27:29`, in UTC (the column says so). */
  time: (rfc3339: string) => {
    const at = new Date(rfc3339);
    return Number.isNaN(at.getTime()) ? rfc3339 : when.format(at);
  },
  kept: (days: number) => `Errors are kept ${n(days)} days.`,
  paths: { request: "/cloud/service/request" },
  refusals: {
    not_found: "Only the people who run this hub see its errors",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include the service's errors",
    not_available: "Service errors are not available on this hub yet",
    invalid_request: "That is not a range or a request id",
    issuer_unavailable: "The hub could not reach its store",
  } as Record<string, string>,
};
