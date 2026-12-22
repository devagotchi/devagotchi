// Every word the /ops/tokens screen shows (ui.md U8). The numbers, the windows offered and the
// calls are the engine's (`ops_tokens_get`, `ops_tool_lists_get`, `ops_call_get`); these are the
// words around them. The keys of `surfaces` are the Rust enum's values, so the types check each
// has its words; `refusals` is checked against the codes the three endpoints declare by
// TokensView.test.ts.

import type { Surface } from "../../../../api/generated/ops.ts";

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);
const plural = (value: number, one: string, many: string) => (value === 1 ? `1 ${one}` : `${n(value)} ${many}`);

export const content = {
  title: "What your AI calls cost",
  lead: "Every call your AI apps made, and what it cost.",
  how: "How this works",
  help: "Every call an AI app made as you through this hub, measured as it was sent: bytes, time and tokens. Text tokens are estimated at about four characters a token; image tokens are exact.",
  loading: "Measuring your calls…",
  reloading: "Measuring again…",
  window: {
    label: "Window",
    hint: "How far back the numbers reach.",
    option: (hours: number) => (hours === 1 ? "The last hour" : hours % 24 === 0 ? `The last ${hours === 24 ? "day" : `${hours / 24} days`}` : `The last ${hours} hours`),
  },
  number: n,
  tokens: (value: number) => plural(value, "token", "tokens"),
  bytes: (value: number) => (value < 1024 ? plural(value, "byte", "bytes") : value < 1024 * 1024 ? `${number.format(Math.round(value / 102.4) / 10)} KiB` : `${number.format(Math.round(value / 104857.6) / 10)} MiB`),
  duration: (ms: number) => (ms < 1000 ? `${n(ms)} ms` : `${number.format(Math.round(ms / 100) / 10)} s`),
  calls: (value: number) => plural(value, "call", "calls"),
  failed: (value: number) => `${n(value)} failed`,
  summary: {
    title: "In this window",
    calls: "Calls",
    text: "Text tokens (estimated)",
    visual: "Image tokens (exact)",
    bytes: "Bytes sent",
    split: "Text and images",
    textShare: (text: number, all: number) => `${n(text)} of ${n(all)} tokens are text`,
    kept: (kept: number) =>
      `This hub keeps the measures of its newest ${n(kept)} calls, in memory: older calls, and calls another instance of the hub served, are not counted.`,
  },
  empty: {
    title: "No calls in this window",
    body: "Calls an AI app makes as you through this hub appear here once they are answered. Choose a longer window, or connect an AI app and ask it for something.",
    next: "Connect an AI app",
  },
  tools: {
    title: "Cost by tool",
    caption: "Each tool's calls in the window and what they cost, the costliest first",
    columns: { tool: "Tool", calls: "Calls", share: "Share of tokens", text: "Text tokens", visual: "Image tokens", bytes: "Bytes" },
  },
  sessions: {
    title: "Cost by session",
    caption: "Each connection an AI app made, the latest first",
    columns: { session: "Session", client: "App", calls: "Calls", tokens: "Tokens", last: "Latest call" },
    none: "No session",
    unknownClient: "Not named",
  },
  lists: {
    title: "What a tool list costs",
    intro: "An AI reads the tool list and the instructions once per session, before its first call.",
    caption: "Each surface's tool list and instructions",
    columns: { surface: "Where", tools: "Tools", list: "List", instructions: "Instructions", tokens: "Tokens (estimated)" },
  },
  surfaces: {
    hub: "This hub, for an app you let do everything",
    local: "devagotchi mcp, on your own machine",
  } satisfies Record<Surface, string>,
  recent: {
    title: "Newest calls",
    caption: "The window's newest calls, newest first",
    columns: { at: "When", tool: "Tool", tokens: "Tokens", took: "Took", bytes: "Bytes", detail: "Detail" },
    open: "Open",
    openLabel: (tool: string, at: string) => `Open the ${tool} call of ${at}`,
    failed: "Failed",
  },
  call: {
    title: (tool: string) => `The ${tool} call`,
    loading: "Reading the call…",
    close: "Close",
    hops: "Where the time went",
    hopsCaption: "Each hop of the call and how long it took, outermost first",
    hopColumns: { name: "Hop", what: "What it is", ms: "Took" },
    requestId: "Its request id, in every log line it left:",
    arguments: "Arguments, as received",
    output: "Answer, as sent",
    none: "Not kept.",
    cut: "Secrets are taken out and long text is cut before it is kept.",
    facts: {
      at: "Answered",
      session: "Session",
      client: "App",
      duration: "Took",
      answer: "Answer",
      argumentsSize: "Arguments",
      text: "Text tokens",
      visual: "Image tokens",
    },
    failed: "It answered with an error.",
  },
  time: (rfc3339: string) => rfc3339.replace("T", " ").replace(/\.\d+Z$/, " UTC"),
  refusedTitle: "The numbers could not be read",
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the three endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub shows no one's calls in a browser", action: "Open your account" },
    not_from_this_hub: { title: "Only this hub's own pages read your calls", action: "Open this page" },
    sign_in_required: { title: "Sign in to see what your calls cost", action: "Sign in" },
    invalid_request: { title: "That window is not one this hub offers", action: "Start again" },
    call_not_kept: { title: "This hub no longer keeps that call", action: "Back to the list" },
    issuer_unavailable: { title: "The hub could not check your sign-in", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** The hub's own pages this screen links to, and its own address (the engine's `TOKENS_PATH`). */
  paths: {
    connect: "/connect",
    here: "/ops/tokens",
  },
} as const;
