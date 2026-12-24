// Runs as the engine answers them (RunView, devagotchi_deploy), one per state the view draws: the
// questions, the install shown first, running with its output, failed, an operator's step with its
// links, paused, finished with the claim link, the server's password to type into the vault, and a
// secret the AI asked for. Addresses are documentation ones (RFC 5737, RFC 2606).

import type { CommandView, InputView, RunView, StepView } from "../../api/generated/deploy.ts";

const at = Date.UTC(2026, 11, 23, 15, 0, 0);

const inputs: InputView[] = [
  { id: "edition", class: "ask", prompt: "Is this the commercial service or a self-hosted hub for yourself?", value: "self-hosted", secret: false, links: [] },
  { id: "domain", class: "ask", prompt: "Which domain will the product launch on?", value: "example.com", secret: false, links: [] },
  { id: "server", class: "ask", prompt: "What is the server's IP address or host name?", value: "203.0.113.10", secret: false, links: [] },
  { id: "ssh_user", class: "ask", prompt: "Which user do I sign in to it as over SSH?", value: "deploy", secret: false, links: [] },
  { id: "owner_email", class: "ask", prompt: "What is your email address?", value: "owner@example.com", secret: false, links: [] },
  { id: "dns_token", class: "page", prompt: "Make an API token at your DNS provider and paste it on your hub, not here.", secret: true, links: [] },
];

function step(id: string, title: string, kind: StepView["kind"], state: StepView["state"], more: Partial<StepView> = {}): StepView {
  return {
    id,
    title,
    kind,
    state,
    show_first: false,
    optional: false,
    checked: false,
    acts: [],
    asks: false,
    answered: false,
    commands: [],
    preview: [],
    links: [],
    attempt: 0,
    ...more,
  };
}

const sshInstall: CommandView[] = [
  { label: "Make the upload's folder", shown: "ssh deploy@203.0.113.10 'mkdir -p /tmp/devagotchi-deploy-r1-1'", state: "done", exit_code: 0, output: "", cut: false },
  {
    label: "Copy deploy/compose to the server",
    shown: "scp -r /home/me/.local/state/devagotchi/deploy/runs/r1/upload/1/compose deploy@203.0.113.10:/tmp/devagotchi-deploy-r1-1/compose",
    state: "done",
    exit_code: 0,
    output: "",
    cut: false,
  },
  { label: "Check that sudo needs no password", shown: "ssh deploy@203.0.113.10 'sudo -n true'", state: "done", exit_code: 0, output: "", cut: false },
  {
    label: "Run",
    shown: "ssh deploy@203.0.113.10 'sudo -n sh -c '\\''cd /tmp/devagotchi-deploy-r1-1/compose && bash install.sh --domain example.com --ip 203.0.113.10 --owner-email owner@example.com'\\'''",
    state: "running",
    output:
      "devagotchi: Docker is here (29.1), Compose 2.40\ndevagotchi: pulling ghcr.io/devagotchi/devagotchi:latest\nlatest: Pulling from devagotchi/devagotchi\n2f9a1c: Pull complete\ndevagotchi: Postgres 19 is up\ndevagotchi: waiting for the hub to answer on 127.0.0.1:8787",
    cut: false,
  },
];

function run(steps: StepView[], more: Partial<RunView> = {}): RunView {
  return {
    schema: "devagotchi.deploy-run/v1",
    run: "r1a2b3c4d5e6",
    state: "running",
    turn: "ai",
    next: "\"Check the server is ready for the install\" is next, the AI's.",
    edition: "self-hosted",
    driver: { client: "claude-code", client_title: "Claude Code", client_version: "2.1.354", model: "Claude Opus", renders_views: false, seen_at: at - 4000 },
    steps,
    inputs,
    plan_approved: true,
    secrets: [],
    acts: ["pause", "stop"],
    events: [
      { seq: 1, at: at - 60000, actor: "ai", words: "Claude Code (Claude Opus) started the run" },
      { seq: 2, at: at - 30000, actor: "ai", words: "Repeats back your answers for your yes: domain: example.com, server: 203.0.113.10" },
      { seq: 3, at: at - 20000, actor: "operator", words: "Confirmed \"Tell me the edition, the domain, the server\" (on this computer's page)" },
    ],
    record: "/home/me/.local/state/devagotchi/deploy/runs/r1a2b3c4d5e6.jsonl",
    plan_source: "the plan this build carries",
    started_at: at - 60000,
    updated_at: at - 4000,
    seq: 3,
    ...more,
  };
}

const ask = (state: StepView["state"], more: Partial<StepView> = {}) =>
  step("ask", "Tell me the edition, the domain, the server, its SSH user and your email", "operator", state, { asks: true, ...more });
const preflight = (state: StepView["state"], more: Partial<StepView> = {}) => step("preflight", "Check the server is ready for the install", "ai", state, more);
const install = (state: StepView["state"], more: Partial<StepView> = {}) =>
  step("install", "Install the hub", "ai", state, { show_first: true, what: "Copy the stack to the server and run its installer.", ...more });
const claim = (state: StepView["state"], more: Partial<StepView> = {}) => step("claim", "Claim your hub", "operator", state, more);
const dnsToken = (state: StepView["state"], more: Partial<StepView> = {}) =>
  step("dns_token", "Make a DNS token, limited to this domain, and paste it on your hub", "operator", state, {
    only_when: "dns_provider is in the catalog",
    links: [
      { purpose: "create", label: "Make the token, limited to this domain", url: "https://dash.cloudflare.com/profile/api-tokens", docs: "https://developers.cloudflare.com/fundamentals/api/get-started/create-token/" },
      { purpose: "paste", label: "Paste it on Cloud Admin, Settings, Providers", url: "https://203.0.113.10:8443/cloud/settings/providers" },
    ],
    ...more,
  });

const done = { state: "done" as const, exit_code: 0 };
const upload = {
  folder: "deploy/compose",
  files: [
    { name: "install.sh", sha256: "3f2a9c0e61d4b8f7a05c2e9d1b6f4a8c7e3d2b1a0f9e8d7c6b5a4f3e2d1c0b9a" },
    { name: "compose.yaml", sha256: "9b8a7f6e5d4c3b2a1f0e9d8c7b6a5f4e3d2c1b0a9f8e7d6c5b4a3f2e1d0c9b8a" },
    { name: "preflight.sh", sha256: "0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d" },
  ],
};
const previewPreflight = [
  "ssh deploy@203.0.113.10 'mkdir -p /tmp/devagotchi-deploy-r1-1'",
  "scp -r /home/me/.local/state/devagotchi/deploy/runs/r1/upload/1/compose deploy@203.0.113.10:/tmp/devagotchi-deploy-r1-1/compose",
  "ssh deploy@203.0.113.10 'bash preflight.sh --edition self-hosted'",
];
const previewInstall = ["ssh deploy@203.0.113.10 'sudo -n sh -c '\\''cd /tmp/devagotchi-deploy-r1-1/compose && bash install.sh --domain example.com'\\'''"];
const claimLink = "https://203.0.113.10:8443/claim#k7Qm-2xP9-dR4t";
const vm140Password = {
  reference: "vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD",
  name: "VM140_SSH_PASSWORD",
  folder: "servers/vm140",
  prompt: "The password you sign in to the server with over SSH. It is kept encrypted on this computer, and only ssh is ever handed it.",
  input: "ssh_password",
};
const password = (state: StepView["state"], more: Partial<StepView> = {}) =>
  step("ssh_password", "Type your server's password on this page: it stays on this computer, never the chat", "operator", state, {
    only_when: undefined,
    no_link: "Typed in this step's own field on this computer's page.",
    secret: vm140Password,
    ...more,
  });

export const fixtures = {
  at,
  asking: run([ask("awaiting_operator"), preflight("waiting"), install("waiting"), claim("waiting")], {
    plan_approved: false,
    next: "\"Tell me the edition, the domain, the server, its SSH user and your email\": the AI asks the operator and repeats the answers back.",
    inputs: inputs.map((input) => ({ ...input, value: undefined })),
    events: [{ seq: 1, at: at - 2000, actor: "ai", words: "Claude Code (Claude Opus) started the run" }],
    seq: 1,
  }),
  planning: run([ask("done"), preflight("next", { upload, preview: previewPreflight }), install("waiting", { upload, preview: previewInstall }), claim("waiting")], {
    plan_approved: false,
    acts: ["approve_plan", "pause", "stop"],
    turn: "operator",
    next: "The operator reads the whole plan, every command filled in, and approves it before anything runs on their server.",
  }),
  confirming: run([ask("awaiting_operator", { answered: true, acts: ["confirm", "change"], note: "The operator gave these in the chat." }), preflight("waiting"), install("waiting"), claim("waiting")], {
    turn: "operator",
    next: "\"Tell me the edition, the domain, the server, its SSH user and your email\" is the operator's.",
  }),
  approving: run(
    [
      ask("done"),
      preflight("done", { commands: [{ label: "Run", shown: "ssh deploy@203.0.113.10 'bash preflight.sh --edition self-hosted'", ...done, output: "arch=x86_64\nos=ubuntu 24.04\ndocker=29.1\npreflight=ready", cut: false }] }),
      install("awaiting_approval", { acts: ["run"], upload, commands: sshInstall.map((command) => ({ ...command, state: "waiting", output: "", exit_code: undefined })) }),
      claim("waiting"),
    ],
    { turn: "operator", next: "\"Install the hub\" waits for the operator's yes before it runs." },
  ),
  running: run([ask("done"), preflight("done"), install("running", { attempt: 1, commands: sshInstall }), claim("waiting")], {
    turn: "engine",
    next: "\"Install the hub\" is running.",
    driver: { client: "codex-mcp-client", client_title: "Codex", client_version: "0.177.4", renders_views: false, seen_at: at - 2000 },
  }),
  failed: run(
    [
      ask("done"),
      preflight("failed", {
        attempt: 1,
        acts: ["retry"],
        reason: "Run: the server could not be reached over SSH: ssh: connect to host 203.0.113.10 port 22: Connection timed out.",
        next: "Check the server's address and user, that your SSH key is loaded (ssh-add -l), and that the server takes SSH from this computer. Then press Try again.",
        commands: [{ label: "Run", shown: "ssh deploy@203.0.113.10 'bash preflight.sh --edition self-hosted'", state: "failed", exit_code: 255, output: "ssh: connect to host 203.0.113.10 port 22: Connection timed out", cut: false }],
      }),
      install("waiting"),
      claim("waiting"),
    ],
    { state: "failed", turn: "operator", acts: ["stop"], next: "A step failed: the operator tries it again or stops the run." },
  ),
  operator: run([ask("done"), preflight("done"), install("done", { commands: sshInstall.map((command) => ({ ...command, ...done })) }), claim("done"), dnsToken("awaiting_operator", { acts: ["confirm", "skip"] })], {
    turn: "operator",
    next: "\"Make a DNS token, limited to this domain, and paste it on your hub\" is the operator's.",
    claim_url: claimLink,
    hub: "https://203.0.113.10:8443",
  }),
  paused: run([ask("done"), preflight("next"), install("waiting"), claim("waiting")], {
    state: "paused",
    turn: "operator",
    acts: ["resume", "stop"],
    next: "Paused by the operator: nothing runs until they resume it.",
  }),
  claimable: run(
    [
      ask("done"),
      preflight("done"),
      install("done", { commands: sshInstall.map((command) => ({ ...command, ...done })) }),
      claim("awaiting_operator", { acts: ["confirm"], links: [{ purpose: "create", label: "Your claim link: yours, one use, one hour", url: claimLink }] }),
    ],
    { turn: "operator", next: "\"Claim your hub\" is the operator's.", claim_url: claimLink, hub: "https://203.0.113.10:8443" },
  ),
  finished: run([ask("done"), preflight("done"), install("done"), claim("done")], {
    state: "finished",
    turn: "nobody",
    acts: [],
    next: "The run is finished.",
    claim_url: claimLink,
    hub: "https://203.0.113.10:8443",
  }),
  password: run([ask("done"), password("awaiting_operator", { acts: ["confirm"] }), preflight("waiting"), install("waiting"), claim("waiting")], {
    plan_approved: false,
    turn: "operator",
    next: "\"Type your server's password on this page: it stays on this computer, never the chat\" is the operator's.",
  }),
  passwordSaved: run([ask("done"), password("done", { secret: { ...vm140Password, saved_at: at - 5000 } }), preflight("next", { upload, preview: previewPreflight }), install("waiting"), claim("waiting")], {
    plan_approved: false,
    acts: ["approve_plan", "pause", "stop"],
    turn: "operator",
    next: "The operator reads the whole plan, every command filled in, and approves it before anything runs on their server.",
  }),
  asked: run([ask("done"), preflight("done"), install("done"), claim("done"), dnsToken("awaiting_operator", { acts: ["confirm", "skip"] })], {
    turn: "operator",
    next: "\"Make a DNS token, limited to this domain, and paste it on your hub\" is the operator's.",
    secrets: [
      {
        reference: "vaultix://local/setup/providers/cloudflare#CLOUDFLARE_DNS_TOKEN",
        name: "CLOUDFLARE_DNS_TOKEN",
        folder: "providers/cloudflare",
        prompt: "The DNS token for example.com, so I can set its records.",
      },
    ],
  }),
  refused: { code: "deploy_act_not_now", message: "That step waits for nothing from you.", next: "Look at where the run stands." },
};
