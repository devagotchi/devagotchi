// Every word Service › Diagnostics shows (ui.md U8). The levels are the engine's
// (`observe_levels_get`, `observe_advanced_set`, `observe_debug_set`, and level 1's flag through
// `flags_set`); these are the words around them. `refusals` is checked against the codes the
// endpoints declare.

const number = new Intl.NumberFormat("en");
const n = (value: number) => number.format(value);

export const content = {
  title: "Diagnostics",
  summary: "How much the service records about itself, for whom, and until when.",
  how: "How this works",
  help: "Turn detail up to find a problem, and it turns itself back down. Every change is on the service's record, with who made it. Level 1 sends the measurements to the telemetry provider; level 2 records one account's calls in full for up to a day; level 3 records everything at debug for up to an hour.",
  loading: "Reading the levels…",
  refusedTitle: "The levels could not be read",
  time: (rfc3339: string) => rfc3339.replace(/^(\d{4}-\d\d-\d\d)T(\d\d:\d\d(?::\d\d)?)(?:\.\d+)?Z$/, "$1 $2 UTC"),
  service: {
    title: "Level 1: send to the telemetry provider",
    sending: (host: string, from: string) => `On: sending traces, metrics and logs to ${host} (set by ${from}).`,
    paused: "Off: sending is paused. The hub keeps measuring itself; nothing leaves.",
    noTarget: "On, but no telemetry provider was connected when the hub started, so nothing is sent. Connect one in Settings › Providers; sending starts at the hub's next start.",
    noTargetOff: "Off, and no telemetry provider was connected when the hub started.",
    changed: (by: string, at: string) => `Changed by ${by} at ${at}.`,
    asShipped: "As it ships: off until it is turned on here.",
    switch: "Send to the telemetry provider",
    hint: "Sampled traces (most requests are kept by share), every metric, and the log.",
    sample: (share: number) => `${number.format(Math.round(share * 1000) / 10)}% of requests' traces are sent and kept when nothing asks for more.`,
    settings: "Settings › Providers",
    settingsPath: "/cloud/settings/providers",
  },
  advanced: {
    title: "Level 2: one account, in full",
    intro: (hours: number) =>
      `An account's calls are logged at debug everywhere they pass, and every one of its requests is kept whole to read step by step; nobody else's change. Up to ${n(hours)} hours, then it turns itself off. People turn it on for themselves on their Calls page; staff who help customers turn it on here.`,
    none: "No account has it on.",
    account: "Account id",
    accountHint: "The customer's account id (acct_…), from Customers › Accounts.",
    hours: "For",
    hoursOption: (hours: number) => (hours === 1 ? "1 hour" : `${n(hours)} hours`),
    turnOn: "Turn on for this account",
    turnOff: "Turn off",
    who: (account: string, by: string, ends: string) => `${account}: turned on by ${by}, ends ${ends}.`,
    noPermission: "Turning it on for a customer is for staff who help customers (support:access).",
  },
  debug: {
    title: "Level 3: the whole hub at debug",
    intro: (minutes: number) => `Every call is logged at debug and every request is kept whole. Up to ${n(minutes)} minutes, then it turns itself off. It records much more: use it for a problem you cannot find at level 2.`,
    on: (by: string, ends: string) => `On: turned on by ${by}, ends ${ends}.`,
    off: "Off.",
    minutes: "For",
    minutesOption: (minutes: number) => `${n(minutes)} minutes`,
    turnOn: "Turn on",
    turnOff: "Turn off now",
    noPermission: "Turning it on is for whoever runs the service (service:manage).",
  },
  ended: {
    title: "Recently",
    none: "Nothing turned on lately.",
    line: (level: number, whom: string, by: string, started: string, ended: string, early: string | null | undefined) =>
      `Level ${level} for ${whom}, turned on by ${by} at ${started}; ${early ? `turned off by ${early} at ${ended}` : `ran out at ${ended}`}.`,
    hub: "the whole hub",
  },
  changing: "Changing…",
  recorded: (recorded: string) => `Done, and on the record: ${recorded}`,
  traces: (hours: number) => `Requests' traces are kept ${n(hours)} hours.`,
  technical: {
    label: "What each level is, technically",
    body: "Level 1 is the ops flag observe.service, exporting over OTLP to the endpoint the config or the telemetry provider in use names. Level 2 marks one account's calls (TraceContext.debug, carried to each machine) and keeps every one of its traces (observe_traces). Level 3 opens every process's debug window. Each window is a row of observe_levels, read by every hub process every 10 seconds, and a step on the home tenant's chain.",
  },
  hoursChoices: [1, 4, 8, 24] as const,
  minutesChoices: [10, 30, 60] as const,
  refusals: {
    not_found: "Only the people who run this hub see its diagnostics",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include this",
    not_available: "Diagnostics are not available on this hub yet",
    invalid_request: "The hub did not take that",
    unknown_account: "No account has this id",
    too_long: "That is longer than the level lasts",
    not_on: "It was not on",
    issuer_unavailable: "The hub could not reach its store",
    unknown_flag: "The hub does not know that switch",
    invalid_rules: "The hub did not take that switch",
    changed_elsewhere: "That switch is changed on its own page",
  } as Record<string, string>,
};
