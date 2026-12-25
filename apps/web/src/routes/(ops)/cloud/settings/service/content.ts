// Every word Cloud Admin → Settings → Service shows (ui.md U8). Each setting's label, help, unit and
// range are the hub's own (`settings_list`, from `config::live`); these are the words around them.
// `refusals` is checked against the codes the settings endpoints declare.

export const service = {
  title: "Service",
  summary: "How the service behaves while it runs.",
  help: "New accounts and their limits, passwords, machine updates, workflow links, visits and feedback. Each card saves on its own, and a save is in force at once, everywhere, and on the audit chain.",
  about: "What these do",
  pinned: "Set in the hub's configuration.",
  deployCount: (n: number) => (n === 1 ? "1 setting" : `${n} settings`),
  loading: "Reading the settings…",
  save: "Save",
  saving: "Saving…",
  saved: (title: string) => `${title}: saved`,
  unchanged: (title: string) => `${title}: nothing changed`,
  changedKeys: (keys: string[]) => `Changed: ${keys.join(", ")}.`,
  range: (unit: string, min: number, max: number) => `${unit}, ${min} to ${max}.`,
  on: "On",
  deployTime: "Set when the service is deployed",
  deployTimeIntro:
    "These are in the hub's config file or its environment, because a screen could not safely change them or the hub needs them before it can read its settings.",
  refusals: {
    not_found: { title: "Not available here" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    not_permitted: { title: "Your role cannot change these" },
    invalid_request: { title: "Not saved" },
    unknown_group: { title: "Not saved" },
    invalid_settings: { title: "Not saved: a value is out of range" },
    issuer_unavailable: { title: "The service could not save just now" },
  } as Record<string, { title: string }>,
};
