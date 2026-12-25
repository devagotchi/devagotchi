// Every word the /connect page shows (ui.md U8). The keys of `surfaces` and `proof` are the
// Rust enums' values, so the types check that each one has its words.

import type { Proof, Surface } from "../../../api/generated/client-catalog.ts";

export const content = {
  title: "Connect your AI to your own servers",
  description:
    "Exact setup for connecting Claude, ChatGPT, Codex, Cursor, VS Code, Gemini, Grok and your own agents to your servers through one remote MCP address.",
  intro:
    "Every client below connects to this hub's one address. Pick yours for the exact steps. Most sign in with OAuth; for an agent that cannot, make an API key limited to what it needs.",
  address: "This hub's MCP address",
  loading: "Loading the clients…",
  failed: "The list of clients did not load",
  retry: "Try again",
  clients: "AI clients",
  plugin: "With the Devagotchi plugin",
  command: "Run",
  snippet: "Or add this to its configuration",
  steps: "In its settings",
  docs: "Its documentation",
  checked: (date: string) => `Checked ${date}`,
  copy: "Copy",
  copied: "Copied",
  copyFailed: "Copy it by hand; the text is selected",
  surfaces: {
    cli: "Command line",
    ide: "Editors",
    desktop: "Desktop apps",
    web: "In the browser",
    api: "APIs",
    "agent-framework": "Agent frameworks",
  } satisfies Record<Surface, string>,
  proof: {
    docs: "From its docs",
    ci: "Tested here",
  } satisfies Record<Proof, string>,
} as const;
