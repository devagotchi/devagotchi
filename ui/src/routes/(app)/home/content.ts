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
  welcome: (name: string | null) => (name ? `Welcome back, ${name}` : "Welcome to Devagotchi"),
  intro: "Your AI works on your own machines through this hub. Here is what it is doing.",
  loading: "Reading your hub…",
  refusedTitle: "Your hub could not be read",
  retry: "Try again",
  signIn: "Sign in",
  live: "Live",
  updated: (at: string) => `Updated ${at}`,
  ago,
  start: {
    title: "Get started",
    description: "A few steps, and your AI runs commands, edits files and searches on your machines, and tells you when it needs you.",
    progress: (done: number, of: number) => `${done} of ${of} done`,
    done: "Done",
    steps: {
      connect: {
        title: "Connect your AI",
        body: "Claude, ChatGPT, Codex, Cursor or VS Code: pick yours and follow two or three steps.",
        action: "Connect your AI",
      },
      machine: {
        title: "Add a machine",
        body: "Your PC, a server or a VPS: one line on it, and your AI can work there.",
        action: "Add a machine",
      },
      run: {
        title: "Run your first command",
        body: "Ask your AI to do something on your machine. These are good first asks.",
        action: "See what to ask",
      },
      phone: {
        title: "Get told on your phone",
        body: "Turn on notifications, and your AI can ask for an approval while you are away and keep working once you answer.",
        action: "Turn on notifications",
      },
      service: {
        title: "Connect a service (optional)",
        body: "Email, payments, GitHub: your AI calls them through the hub and never sees the keys.",
        action: "Connect a service",
      },
    },
    allDone: "You are set up. Everything your AI does shows up below, as it happens.",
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
  waiting: {
    title: "Waiting for you",
    all: { label: (n: number) => `See all ${n}`, path: "/asks" },
  },
  map: {
    title: "Your setup",
    you: "You",
    signedIn: "Signed in",
    connected: "Connected",
    hub: "Devagotchi",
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
