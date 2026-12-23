// Every word the home dashboard (/home) shows (ui.md U8). The machines, the calls, the apps and
// the clients' connect steps are the engine's; these are the words around them.

const relative = new Intl.RelativeTimeFormat("en", { numeric: "auto" });

/** "3 min ago", "yesterday": how long ago an RFC 3339 time was, from `now` (ms). */
function ago(rfc3339: string, now: number): string {
  const seconds = Math.round((new Date(rfc3339).getTime() - now) / 1000);
  const steps: Array<[Intl.RelativeTimeFormatUnit, number]> = [
    ["second", 60],
    ["minute", 60],
    ["hour", 24],
    ["day", 7],
    ["week", 4.35],
    ["month", 12],
  ];
  let value = seconds;
  for (const [unit, size] of steps) {
    if (Math.abs(value) < size) return relative.format(Math.round(value), unit);
    value /= size;
  }
  return relative.format(Math.round(value), "year");
}

export const content = {
  title: "Home",
  welcome: (name: string | null) => (name ? `Welcome back, ${name}` : "Welcome"),
  summary: "Here is what your AI is doing.",
  how: "How this works",
  help: "Your AI works on your own machines through this hub. Each call it makes shows here as it happens, with how long it took and whether it worked; this page reads the hub again every few seconds while it is open.",
  loading: "Reading your hub…",
  refusedTitle: "Your hub could not be read",
  retry: "Try again",
  signIn: "Sign in",
  live: "Live",
  updated: (at: string) => `Updated ${at}`,
  ago,
  start: {
    title: "Get started",
    description: "A few steps, and your AI works on your machines.",
    progress: (done: number, of: number) => `${done} of ${of} done`,
    done: "Done",
    steps: {
      connect: {
        title: "Connect your AI",
        body: "Claude, ChatGPT, Codex, Cursor or VS Code.",
        action: "Connect your AI",
      },
      machine: {
        title: "Add a machine",
        body: "Your PC, a server or a VPS.",
        action: "Add a machine",
      },
      run: {
        title: "Run your first command",
        body: "Ask your AI to do something on your machine.",
        action: "See what to ask",
      },
      phone: {
        title: "Get told on your phone",
        body: "Approve what your AI asks while you are away.",
        action: "Turn on notifications",
      },
      service: {
        title: "Connect a service (optional)",
        body: "Email, payments, GitHub, without your AI seeing the keys.",
        action: "Connect a service",
      },
    },
    allDone: "You are set up.",
  },
  stats: {
    machines: "Machines online",
    machinesOf: (online: number, all: number) => `${online} of ${all}`,
    calls: "AI calls, last 24 hours",
    success: "Succeeded",
    successRate: (rate: number) => `${rate}%`,
    apps: "AI apps connected",
  },
  finish: {
    title: "Finish your account",
    body: "Choose your username, the name the hub greets you by, and where it writes to you.",
    action: "Finish now",
    path: "/welcome",
  },
  /** What Home offers once the account is in (ADR 0020): never required, each one step away. */
  offers: {
    passkey: {
      title: "Sign in without typing a password",
      body: "Add a passkey: your phone's or computer's fingerprint, face or PIN signs you in, and nobody can phish it.",
      action: "Add a passkey",
      path: "/account#passkeys",
    },
    propagate: {
      title: "Use this same login on the suite's other apps",
      body: (issuer: string) => `Make the same login at ${issuer}, so one sign-in reaches every app you use there. This is what it would send; never your password:`,
      fields: { username: "Username", email: "Email", first_name: "First name", last_name: "Last name" } as Record<string, string>,
      yes: "Yes, make it",
      no: "No thanks",
      answered: { yes: "Noted: your login will be made there.", no: "Noted: we will not ask again." } as Record<string, string>,
    },
  },
  waiting: {
    title: "Waiting for you",
    all: { label: (n: number) => `See all ${n}`, path: "/asks" },
  },
  map: {
    title: "Your setup",
    you: "You",
    signedIn: "Signed in",
    connected: "Connected",
    hub: "Your hub",
    summary: (apps: number, machines: number, online: number) =>
      apps === 0 && machines === 0
        ? "You and your hub: connect an AI app and add a machine to fill this in."
        : `You, ${apps} AI app${apps === 1 ? "" : "s"}, your hub and ${machines} machine${machines === 1 ? "" : "s"}, ${online} online.`,
  },
  pace: {
    label: "Calls, last two hours",
    valueText: (n: number) => (n === 1 ? "1 in the last ten minutes" : `${n} in the last ten minutes`),
  },
  tools: {
    title: "What your AI used",
    description: "Calls by tool in the last 24 hours.",
    calls: (n: number) => (n === 1 ? "1 call" : `${n} calls`),
    empty: "Nothing yet. When your AI calls a tool, it is counted here.",
  },
  machines: {
    title: "Your machines",
    label: "Your machines",
    add: "Add a machine",
    status: {
      online: "Online",
      link_up_broker_silent: "Connected, not answering",
      offline: "Offline",
      not_enrolled: "Not joined yet",
      revoked: "Revoked",
    } as Record<string, string>,
    build: (build: string) => `build ${build}`,
    joined: (at: string) => `joined ${at}`,
    empty: {
      title: "No machines yet",
      body: "Add your PC or a server, and your AI can run commands and edit files there.",
    },
  },
  activity: {
    title: "Live activity",
    label: "What your AI did, newest first",
    failed: "Failed",
    ok: "Done",
    took: (ms: number) => (ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(1)} s`),
    empty: {
      title: "Nothing yet",
      body: "Connect your AI and ask it to do something. Each call shows up here as it happens.",
    },
  },
  guide: {
    title: "Connect your AI",
    description: "Pick the AI you use. Its steps follow, with everything to copy.",
    close: "Close",
    back: "Pick another",
    loading: "Reading how each AI connects…",
    address: "Your hub's address",
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Copy it by hand; the text is selected",
    surfaces: {
      desktop: "Desktop apps",
      cli: "In a terminal",
      ide: "In your editor",
      web: "In the browser",
      api: "In your own code",
      "agent-framework": "Agent frameworks",
    } as Record<string, string>,
    command: "Run this",
    configAt: (os: string, path: string) => `${os}: ${path}`,
    snippet: "Add this to its config",
    steps: "Then",
    plugin: "Or install the plugin",
    os: { macos: "macOS", linux: "Linux", windows: "Windows" } as Record<string, string>,
  },
  asks: {
    title: "What to ask your AI",
    description: "Copy one into Claude, ChatGPT or Codex. Your AI picks the machine and the tools.",
    close: "Close",
    prompts: (machine: string) => [
      `List the biggest folders in my home directory on ${machine}.`,
      `On ${machine}, find every TODO in my projects and summarize them.`,
      `Check what is using the most memory on ${machine} right now.`,
      `On ${machine}, create a README for the project in ~/code and show me the diff.`,
    ],
    anyMachine: "my machine",
  },
  paths: { addMachine: "/machines/add", connections: "/connections", notify: "/notify", signIn: "/auth/login?return_to=%2Fhome" },
  /** The tools that do work on a machine: one of them called is a first command run. */
  machineTools: [
    "operation_start",
    "read_file",
    "write_file",
    "edit_block",
    "list_directory",
    "search_files",
    "start_search",
    "list_processes",
    "read_multiple_files",
    "get_file_info",
  ],
};
