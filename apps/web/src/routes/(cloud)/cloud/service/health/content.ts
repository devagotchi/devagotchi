// Every word Service › Health shows (ui.md U8). The numbers are the engine's (`observe_health_get`,
// from the hub's own measurements); these are the words around them, plain first, the technical
// names one step away. `refusals` is checked against the codes the endpoint declares.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);

export const content = {
  title: "Health",
  summary: "How fast the service answers, what fails, and whether it keeps its promises.",
  how: "How this works",
  help: "The hub measures every request, AI tool call, database query and outside call itself, each minute, and keeps the minutes 2 days and the hours 35 days in its own database: nothing here needs an outside service. Times are percentiles: p95 means 95 of 100 were at least this fast.",
  loading: "Reading the measurements…",
  refusedTitle: "The measurements could not be read",
  range: { label: "Range", hours: { 1: "Last hour", 24: "Last day", 168: "Last week" } as Record<number, string> },
  ranges: [1, 24, 168] as const,
  empty: {
    title: "Nothing measured in this range yet",
    body: "The hub keeps a minute's measurements once it is over. Use the service for a minute, then read again.",
  },
  figures: {
    requests: "Requests",
    perMinute: (value: number) => `${n(value)} a minute`,
    errorRate: "Failed (5xx)",
    refused: "Refused",
    p95: "95 of 100 within",
    toolCalls: "AI tool calls",
    toolErrors: (errors: number) => (errors === 0 ? "none failed" : `${n(errors)} failed`),
    queries: "Database, 95 of 100 within",
    memory: "Memory",
  },
  spark: { requests: "Requests each step", latency: "95th percentile each step" },
  ms: (value: number | null | undefined) =>
    value === null || value === undefined
      ? "—"
      : value >= 1000
        ? `${number.format(Math.round(value / 10) / 100)}\u00a0s`
        : value >= 100
          ? `${number.format(Math.round(value))}\u00a0ms`
          : `${number.format(value)}\u00a0ms`,
  share: (value: number | null | undefined) => (value === null || value === undefined ? "—" : `${number.format(Math.round(value * 10_000) / 100)}%`),
  bytes: (value: number | null | undefined) => {
    if (value === null || value === undefined) return "—";
    const mib = value / (1024 * 1024);
    return mib >= 1024 ? `${number.format(Math.round(mib / 102.4) / 10)} GiB` : `${number.format(Math.round(mib * 10) / 10)} MiB`;
  },
  objectives: {
    title: "Promises (service level objectives)",
    intro: "What the service promises over 28 days, how much it kept, and how much room for failure is left before it breaks the promise.",
    budget: "Room left for failure",
    budgetText: (left: number | null | undefined) =>
      left === null || left === undefined ? "Not enough calls yet" : left < 0 ? `Overspent by ${number.format(Math.round(-left * 1000) / 10)}%` : `${number.format(Math.round(left * 1000) / 10)}% left`,
    target: (target: number, goodIs: string, days: number) => `${number.format(target * 100)}% ${goodIs}, over ${days} days`,
    kept: (good: number, total: number) => (total === 0 ? "No calls yet" : `${n(good)} of ${n(total)} kept the promise`),
    burn: (burn: number | null | undefined) =>
      burn === null || burn === undefined
        ? "No calls in the last hour"
        : burn === 0
          ? "Last hour: none missed"
          : burn <= 1
            ? `Last hour: within budget (${number.format(burn)}× the steady rate)`
            : `Last hour: spending ${number.format(burn)}× faster than the promise allows`,
    tooFew: (target: number, good: number, total: number) =>
      `Too few calls to judge yet: ${n(good)} of ${n(total)} kept it so far, and a ${number.format(target * 100)}% promise needs at least ${n(Math.ceil(1 / (1 - target)))} in 28 days.`,
    states: {
      met: "Kept",
      at_risk: "At risk",
      missed: "Broken",
      too_few: "Too few calls",
      not_measured: "Not measured yet",
    } as Record<string, string>,
    alerts: "Alerts on the budget's burn are not built yet (platform-foundations F4): watch this page, or the telemetry provider's own alerts.",
  },
  charts: {
    time: "Time",
    table: "Show the numbers",
    empty: "Nothing measured in this range yet.",
    loading: "Reading the measurements",
    traffic: { title: "Requests and failures", legend: "Requests", ok: "Answered", refused: "Refused (4xx)", errors: "Failed (5xx)" },
    latency: { title: "How long requests took", legend: "Percentile", p50: "Half within", p95: "95 of 100 within" },
    tools: { title: "AI tool calls", legend: "Calls", calls: "Calls", errors: "Failed", summary: (calls: number, failed: string) => `${n(calls)} calls, ${failed}.` },
    memory: { title: "Memory", legend: "Memory" },
    cpu: { title: "CPU", legend: "CPU" },
    summary: (requests: number, hours: number) => `${n(requests)} requests over the ${hours === 1 ? "last hour" : hours === 24 ? "last day" : "last week"}.`,
  },
  routes: {
    title: "Each page and API",
    caption: "Requests by route template and method",
    columns: { route: "Route", requests: "Requests", failed: "Failed", refused: "Refused", p50: "p50", p95: "p95", p99: "p99" },
    unmatched: "The app's pages and files",
    none: "No request in this range.",
  },
  tools: {
    title: "Each AI tool",
    caption: "MCP tool calls by tool",
    columns: { tool: "Tool", via: "Answered by", calls: "Calls", errors: "Failed", p50: "p50", p95: "p95", p99: "p99" },
    via: { hub: "The hub", machine: "A machine" } as Record<string, string>,
    none: "No AI tool call in this range.",
  },
  database: {
    title: "The database",
    queries: "Queries",
    pool: "Connections in use",
    poolText: (used: number | null | undefined, idle: number | null | undefined) =>
      used === null || used === undefined ? "—" : `${n(used)} in use, ${n(idle ?? 0)} idle`,
    wait: "Waited for a connection (p95)",
    retries: "Transactions run again",
    retriesText: (retried: number, gaveUp: number) => (gaveUp > 0 ? `${n(retried)}, ${n(gaveUp)} gave up` : n(retried)),
    tables: { title: "Where the time went", caption: "Query time by table", columns: { table: "Table", operation: "Operation", queries: "Queries", p95: "p95", total: "Total time" }, none: "No table (BEGIN, COMMIT, a setting)" },
    none: "No query in this range.",
  },
  outside: {
    title: "Outside services",
    caption: "Calls to providers' APIs by host",
    columns: { host: "Host", calls: "Calls", errors: "Failed", p50: "p50", p95: "p95" },
    none: "No call to an outside service in this range.",
  },
  process: {
    title: "The hub's processes",
    processes: (count: number) => (count === 1 ? "1 process measuring" : `${n(count)} processes measuring`),
    memory: "Memory",
    cpu: "CPU",
    cpuText: (value: number | null | undefined) => (value === null || value === undefined ? "—" : `${number.format(value)}% of a core`),
    files: "Open files",
    threads: "Threads",
    tasks: "Tasks running",
    count: (value: number | null | undefined) => (value === null || value === undefined ? "—" : n(Math.round(value))),
    notHere: "Memory, CPU and open files are read on Linux, where the service runs; this hub runs elsewhere.",
  },
  dropped: (minutes: number, errors: number, traces: number) =>
    `Since it started, this process could not keep ${n(minutes)} minutes of measurements, ${n(errors)} errors and ${n(traces)} traces: the database was slow or away.`,
  technical: {
    label: "The measurements' technical names",
    body: "http.server.request.duration by http.route; devagotchi.mcp.tool.duration by tool, outcome and via; db.client.operation.duration by db.collection.name; db.client.connection.count; http.client.request.duration by server.address; process.memory.usage, process.cpu.time, process.unix.file_descriptor.count. OpenTelemetry's names, read by the hub's own reader each minute.",
  },
  build: (build: string, channel: string) => `Build ${build}, ${channel}`,
  /** A table's words, for rows of `noun` (routes, tools). */
  table: (noun: string) => ({
    search: `Search ${noun}`,
    clear: "Clear the search",
    noMatch: `No ${noun.replace(/s$/, "")} matches the search.`,
    results: (shown: number, total: number) => (shown === total ? `${n(total)} ${noun}` : `${n(shown)} of ${n(total)} ${noun}`),
    page: (from: number, to: number, total: number) => `${n(from)} to ${n(to)} of ${n(total)}`,
    pages: "Pages",
    previous: "Previous",
    next: "Next",
    loading: `Reading ${noun}`,
  }),
  refusals: {
    not_found: "Only the people who run this hub see its health",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include the service's health",
    not_available: "Service health is not available on this hub yet",
    invalid_request: "That range is not offered",
    issuer_unavailable: "The hub could not reach its store",
  } as Record<string, string>,
};
