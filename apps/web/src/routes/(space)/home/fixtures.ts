// The answers the home dashboard's stories and tests show, typed against the generated types: a
// change to the Rust shape stops these from compiling. Shaped as the hub writes them
// (`machines_list`, `ops_tokens_get`, `identity_apps_list`, `identity_session_get`,
// `connectors_list`, `asks_list`), with a made-up person, machines and calls.

import { ApiError } from "../../../api/call.ts";
import type { ConnectorsAnswer, Rendered } from "../../../api/generated/client-catalog.ts";
import type { ConnectedApps, ProfileAnswer, PropagationAnswer, SessionAnswer } from "../../../api/generated/identity.ts";
import type { AsksAnswer } from "../../../api/generated/input.ts";
import type { MachinesAnswer } from "../../../api/generated/machines.ts";
import type { CallSummary, Cost, TokensAnswer } from "../../../api/generated/ops.ts";
import type { Dashboard } from "./state.ts";

/** A fixed now, so every story and test shows the same times. */
export const NOW = Date.parse("2026-12-11T15:00:00Z");

const session: SessionAnswer = { builtin: false, needs_profile: false, signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [], flags: { "notify.push": true, "connections.on": true }, entitlements: {} };

const cost = (text: number, ms: number): Cost => ({
  answer_bytes: text * 4,
  argument_bytes: 120,
  duration_ms: ms,
  text_tokens: text,
  visual_tokens: 0,
});

const call = (seq: number, minutesAgo: number, tool: string, failed = false, ms = 140): CallSummary => ({
  seq,
  at: new Date(NOW - minutesAgo * 60_000).toISOString(),
  tool,
  session: "s-1",
  failed,
  cost: cost(300, ms),
  request_id: null,
  hops: [],
});

const noActivity: TokensAnswer = {
  hours: 24,
  windows: [1, 24, 168],
  since: new Date(NOW - 24 * 3_600_000).toISOString(),
  calls: 0,
  failed: 0,
  total: cost(0, 0),
  tools: [],
  sessions: [],
  recent: [],
  kept: 0,
};

const busy: TokensAnswer = {
  ...noActivity,
  calls: 42,
  failed: 2,
  total: cost(18_400, 9_200),
  tools: [
    { tool: "read_file", calls: 17, failed: 0, cost: cost(9_000, 2_100) },
    { tool: "operation_start", calls: 11, failed: 2, cost: cost(4_200, 5_300) },
    { tool: "search_files", calls: 8, failed: 0, cost: cost(3_100, 1_200) },
    { tool: "edit_block", calls: 6, failed: 0, cost: cost(2_100, 600) },
  ],
  recent: [
    call(42, 0.2, "edit_block"),
    call(41, 0.6, "read_file"),
    call(40, 1, "operation_start", true, 2_400),
    call(39, 3, "search_files", false, 880),
    call(38, 9, "read_file"),
    call(37, 30, "operation_start", false, 1_300),
  ],
  kept: 42,
};

const laptop = {
  name: "sam-laptop",
  kind: "linked",
  status: "online",
  enrolled_at: Math.round((NOW - 3 * 86_400_000) / 1000),
  owned: true,
  build: "0.9.3",
  update: null,
  note: null,
  next: null,
};

const server: MachinesAnswer["machines"][number] = {
  name: "build-box",
  kind: "linked",
  status: "offline",
  enrolled_at: Math.round((NOW - 20 * 86_400_000) / 1000),
  owned: true,
  build: "0.9.2",
  update: null,
  note: "Its link has not dialled in since yesterday.",
  next: "Start it on that machine: devagotchi link start",
};

const claudeApp: ConnectedApps = {
  apps: [{ id: "app-1", name: "Claude", switches: [], active_at: new Date(NOW - 60_000).toISOString(), session_ends_at: null }],
};

/** Signed in a minute ago: nothing connected, no machine, no calls. */
export const fresh: Dashboard = {
  session,
  machines: { machines: [] },
  activity: noActivity,
  apps: { apps: [] },
};

/** Claude connected and the laptop added, nothing run yet; no phone told. */
export const halfway: Dashboard = {
  session,
  machines: { machines: [laptop] },
  activity: { ...noActivity, calls: 1, tools: [{ tool: "machines", calls: 1, failed: 0, cost: cost(120, 40) }], recent: [call(1, 2, "machines")], kept: 1 },
  apps: claudeApp,
  push: { available: true, public_key: "BKv2c2Vn8n0qkQ", phones: 0 },
};

/** A working day: two machines, one offline, and forty calls; told on one phone. */
export const working: Dashboard = {
  session,
  machines: { machines: [laptop, server] },
  activity: busy,
  apps: claudeApp,
  push: { available: true, public_key: "BKv2c2Vn8n0qkQ", phones: 1 },
};

/** What waits for Sam (`asks_list`): a machine joining, approved here with the code it shows, and
 *  a step as root that opens its own page. */
const asks: AsksAnswer = {
  unread: [],
  asks: [
    {
      id: "join:web-1",
      kind: "join",
      title: "web-1 asks to join",
      detail: "Type the code it shows to let it in. It joins as yours.",
      asked_by: null,
      machine: "web-1",
      asked_at: null,
      expires_at: Math.round((NOW + 15 * 60_000) / 1000),
      page: "/asks",
      answer: "code",
    },
    {
      id: "root_step:rs_1",
      kind: "root_step",
      title: "Claude asks to run as root on build-box",
      detail: "apt-get install -y nginx",
      asked_by: "Claude",
      machine: "build-box",
      asked_at: Math.round((NOW - 2 * 60_000) / 1000),
      expires_at: Math.round((NOW + 13 * 60_000) / 1000),
      page: "/machines/root-steps/rs_1",
      answer: "page",
    },
  ],
};

/** A working day with two things waiting for Sam: the card at the top of Home. */
export const waiting: Dashboard = { ...working, asks };

const client = (id: string, name: string, surface: Rendered["surface"], extra: Partial<Rendered>): Rendered => ({
  id,
  name,
  vendor: "",
  surface,
  remote_mcp: true,
  kind: "ui-steps",
  plugin: null,
  command: null,
  snippet: null,
  key_snippet: null,
  config_path: null,
  project_config_path: null,
  format: null,
  steps: [],
  instructions_file: null,
  plan_limits: null,
  proof: "docs",
  checked_on: "2026-11-10",
  docs: [],
  gaps: null,
  ...extra,
});

/** Three clients, one of each way of connecting: steps in an app, a command, a config file. */
export const catalog: ConnectorsAnswer = {
  schema: "devagotchi.connectors/v1",
  mcp_url: "https://hub.example.org/mcp",
  connectors: [
    client("claude-web", "Claude (claude.ai web)", "web", {
      steps: [
        "Customize > Connectors",
        "Click + Add > Add custom connector",
        "Enter the name Devagotchi and the URL https://hub.example.org/mcp, then continue",
        "Click Add",
      ],
    }),
    client("claude-code", "Claude Code", "cli", {
      kind: "cli-command",
      command: "claude mcp add --transport http devagotchi https://hub.example.org/mcp",
      steps: ["Run /mcp in Claude Code and sign in"],
    }),
    client("cursor", "Cursor", "ide", {
      kind: "config-file",
      format: "json",
      snippet: '{\n  "mcpServers": {\n    "devagotchi": { "url": "https://hub.example.org/mcp" }\n  }\n}',
      config_path: { macos: "~/.cursor/mcp.json", linux: "~/.cursor/mcp.json", windows: "%USERPROFILE%\\.cursor\\mcp.json" },
    }),
  ],
};

export const signedOut = new ApiError("sign_in_required", "Sign in to see your hub.", "/auth/login?return_to=%2Fhome", 401);

/** A finished account with no passkey yet (Home offers one), on a hub that trusts a sign-in issuer
 * (Home offers, once, the same login there). */
const profile: ProfileAnswer = {
  username: "sam",
  name: "Sam Rivera",
  email: "sam@example.com",
  email_verified: false,
  sign_in_email: "sam@example.com",
  google: { offered: false, linked: false, href: null },
  first_name: "Sam",
  last_name: "Rivera",
  age_attested: true,
  age_required: 16,
  passkeys: 0,
  fields: { first_name: "required", last_name: "required", username: "required", email: "required", age: "required" },
};

const propagation: PropagationAnswer = {
  offered: true,
  issuer: { url: "https://id.example.test" },
  sends: [
    { field: "username", value: "sam" },
    { field: "email", value: "sam@example.com" },
    { field: "first_name", value: "Sam" },
    { field: "last_name", value: "Rivera" },
  ],
  answer: null,
};

/** Working, with both offers on Home. */
export const offered: Dashboard = { ...working, profile, propagation };

