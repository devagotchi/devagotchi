// Every word Cloud Admin → Settings → Service shows (ui.md U8). Each setting's label, help, unit and
// range are the hub's own (`settings_list`, from `config::live`); these are the words around them.
// `refusals` is checked against the codes the settings endpoints declare.

export const service = {
  title: "Service",
  intro:
    "How this service behaves while it runs: new accounts and their limits, passwords, machine updates, workflow links, visits and feedback. A save is in force at once, everywhere, and on the audit chain.",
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
    needs_owner: { title: "Only the owner or an operator changes these" },
    invalid_request: { title: "Not saved" },
    unknown_group: { title: "Not saved" },
    invalid_settings: { title: "Not saved: a value is out of range" },
    issuer_unavailable: { title: "The service could not save just now" },
  } as Record<string, { title: string }>,
};
