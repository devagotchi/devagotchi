// Every word the /ops/calls screen shows (ui.md U8): the build this hub runs, the dev stats
// switch, each call's hops in milliseconds, and the diagnostics export. The numbers are the
// engine's (`ops_dev_stats_get`, `ops_dev_stats_set`, `ops_tokens_get`,
// `ops_diagnostics_export`); `refusals` is checked against the codes they declare by
// CallsView.test.ts.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);

export const content = {
  title: "Your calls, hop by hop",
  summary: "Where the time of each AI call went.",
  how: "How this works",
  help: "Which build this hub runs, and where the time of each AI call went: the hub, the machine's link, the broker. Switch dev stats on to log your calls in detail everywhere they pass, then export one file an AI can read.",
  loading: "Reading your calls…",
  number: n,
  about: {
    title: "About this hub",
    build: "Build",
    channel: "Channel",
    channels: {
      release: "Release",
      main: "Main (the newest build, the dev app)",
      ci: "CI build (the dev app)",
      dev: "Built here (the dev app)",
    } as Record<string, string | undefined>,
  },
  devStats: {
    title: "Dev stats",
    on: (until: string) => `On until ${until}. Every call you make is logged at debug level on the hub, its link and its broker, under its request id, and every one of your requests is kept whole to read hop by hop. Nobody else's calls change.`,
    bySupport: (until: string) =>
      `Someone who helps run this hub turned it on for you until ${until}, to look into a problem with you: your calls are logged in detail until then. Switch it off whenever you like.`,
    off: (hours: number) => `Off. Switched on, it logs your calls in detail for ${hours} hours, then turns itself off.`,
    switchOn: (hours: number) => `Switch on for ${hours} hours`,
    switchOff: "Switch off",
  },
  calls: {
    title: "Newest calls",
    caption: "Your newest calls with each hop's time, newest first",
    columns: { at: "When", tool: "Tool", id: "Request id", took: "Took", hops: "Hops", tokens: "Tokens" },
    none: "No call yet: connect an AI app and ask it for something.",
    failed: "Failed",
  },
  waterfall: {
    title: "The newest call, hop by hop",
    label: (tool: string, id: string) => `${tool}, request ${id}`,
    none: "No call with hops yet.",
    words: {
      step: "Hop",
      start: "Started",
      took: "Took",
      whole: "Each hop is timed as a whole by the process it ran in, so it is drawn centred in the hop around it.",
      empty: "No hops were recorded for this call.",
      kinds: { request: "The whole call", tool: "Tool call", query: "Query", outside: "Outside call", hop: "Hop", span: "Step" },
    },
  },
  drawer: {
    summary: (build: string, calls: number) => `Dev stats · ${build} · ${n(calls)} ${calls === 1 ? "call" : "calls"} in the last hour`,
    label: "Your newest calls, with each hop's time",
    open: "Open the calls page",
    none: "No call in the last hour.",
  },
  export: {
    title: "Export diagnostics",
    intro:
      "One zip of your calls, their hops, the hub's log lines of them and this page's own record, every secret replaced with <redacted>. The hub keeps it 7 days, so an AI connected as you can read it with diagnostics_get.",
    make: "Export diagnostics",
    making: "Making the bundle…",
    made: (name: string, bytes: string, redacted: number) => `${name}: ${bytes}, ${n(redacted)} ${redacted === 1 ? "secret" : "secrets"} redacted.`,
    dropped: (lines: number) => `${n(lines)} old log lines were dropped to keep it under 50 MB.`,
    save: "Save the zip",
    share: "Share",
  },
  bytes: (value: number) => (value < 1024 ? `${n(value)} bytes` : value < 1024 * 1024 ? `${number.format(Math.round(value / 102.4) / 10)} KiB` : `${number.format(Math.round(value / 104857.6) / 10)} MiB`),
  time: (rfc3339: string) => rfc3339.replace("T", " ").replace(/\.\d+Z$/, " UTC"),
  refusedTitle: "Your calls could not be read",
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the four endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub shows no one's calls in a browser", action: "Open your account" },
    not_from_this_hub: { title: "Only this hub's own pages read your calls", action: "Open this page" },
    sign_in_required: { title: "Sign in to see your calls", action: "Sign in" },
    invalid_request: { title: "The hub did not take that", action: "Start again" },
    issuer_unavailable: { title: "The hub could not check your sign-in", action: "Try again" },
    export_failed: { title: "The bundle could not be made", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** This screen's own address (the engine's `CALLS_PATH`). */
  paths: {
    here: "/ops/calls",
  },
} as const;
