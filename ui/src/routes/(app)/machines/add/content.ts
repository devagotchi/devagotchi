// Every word the add-a-machine screen (/machines/add) shows (ui.md U8). The lines, the code's
// expiry, where to approve, and where the machine is now (with the hub's own message and next)
// are the engine's (`machines_add`, `machines_ready_get`); these are the words around them. The
// keys of `systems` are the screen's choices, and of `states` the Rust enum's values, so the
// types check that each has its words; `refusals` is checked against the codes the two
// endpoints declare by AddMachineView.test.ts.

import type { ReadyState } from "../../../../api/generated/machines.ts";

export type System = "linux" | "windows" | "macos";

export const content = {
  title: "Add a machine",
  summary: "One line on your computer, and your AI can work there.",
  how: "How this works",
  help: "Choose the machine's system and a name, and run the line it gives on that machine. The machine shows a code; you approve it here, and it joins your account. It takes about a minute.",
  choose: {
    systems: "Which system does it run?",
    name: "Its name",
    nameHint: "How you and your AI will call it: lowercase letters, digits and dashes.",
    submit: "Get its line",
    adding: "Getting its line…",
  },
  systems: {
    linux: "Linux",
    windows: "Windows",
    macos: "macOS",
  } satisfies Record<System, string>,
  run: {
    title: (name: string) => `Run this on ${name}`,
    where: {
      linux: "Paste it in a terminal. No sudo: it installs for you and starts with the computer.",
      windows: "Paste it in PowerShell. No administrator: it installs for you and starts with the computer.",
      macos: "Paste it in Terminal. No sudo: it installs for you and starts with the computer.",
    } satisfies Record<System, string>,
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Copy it by hand; the line is selected",
  },
  code: {
    title: "Approve the code it shows",
    body: "The machine prints a code like BCDF-GHJK. Open the approve page, check it matches, and approve it.",
    open: "Open the approve page",
    none: "This line carries its own one-time code: the machine joins by itself.",
    expires: (at: string) => `The line works until ${at}.`,
  },
  states: {
    not_enrolled: "Waiting for its code to be approved…",
    offline: "Approved. Waiting for it to come online…",
    link_up_broker_silent: "Connected. Waiting for it to answer…",
    online: "It is online",
    revoked: "It was revoked",
  } satisfies Record<ReadyState, string>,
  watching: "This page watches it for you; there is nothing to refresh.",
  online: {
    body: (name: string) => `${name} is ready. Ask your AI to work on it.`,
    next: "Add another machine",
  },
  timedOut: {
    title: "It did not come online in time",
    body: "The line's code expired before the machine came online. Check the machine is on and online, then start again for a fresh line.",
    retry: "Start again",
  },
  unreachable: "The hub did not answer just now; still trying.",
  time: (unixSeconds: number) =>
    new Intl.DateTimeFormat("en", { timeStyle: "short", timeZone: "UTC" }).format(new Date(unixSeconds * 1000)) + " UTC",
  refusedTitle: "The machine could not be added",
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the two endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub adds machines through its operator", action: "Open this hub" },
    not_from_this_hub: { title: "Only this hub's own pages add a machine", action: "Open this page" },
    sign_in_required: { title: "Sign in to add a machine", action: "Sign in" },
    invalid_request: { title: "The hub did not understand that", action: "Start again" },
    invalid_name: { title: "That name will not do", action: "Choose another name" },
    name_taken: { title: "That name is already in use", action: "Choose another name" },
    machine_limit: { title: "Your account holds all the machines it can", action: "Open your account" },
    plan_limit: { title: "Your plan holds all the machines it can", action: "Open your account" },
    early_access: { title: "This hub is still letting people in", action: "Open your account" },
    issuer_unavailable: { title: "The hub could not do that just now", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** The help beside the screen, by the ids of the hub's knowledge (.ai/ui/patterns/knowledge.md). */
  knowledge: {
    words: "Words here:",
    terms: ["machines.machine.term", "machines.broker.term"],
    why: "machines.join.one-line",
    close: "Close",
    factsHeading: "While you wait: did you know?",
    factDomains: ["machines", "agenticff"],
    source: "Source",
    next: "Another",
  },
  /** The screen's own address (the engine's `ADD_PATH`). */
  paths: {
    here: "/machines/add",
  },
} as const;
