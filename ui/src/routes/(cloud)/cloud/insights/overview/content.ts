// Every word Activity's Visitors and sign-ups page shows (ui.md U8). The numbers are the engine's (`ops_insights_get`); these
// are the words around them. `refusals` is checked against the codes the endpoint declares.

export const content = {
  title: "Visitors and sign-ups",
  summary: "Who came, who joined, and how far they got.",
  how: "How this works",
  help: "Visits and first steps are counted from the moment the service starts with measurements on: totals only, never one visitor, and no outside tracker.",
  loading: "Reading the numbers…",
  refusedTitle: "The numbers could not be read",
  range: { label: "Range", days: (n: number) => `${n} days` },
  off: {
    title: "This hub keeps no measurements",
    body: "Turn measurements on to count visits and first steps.",
  },
  kept: (days: number) => `Visits are kept ${days} days, then only the daily totals remain.`,
  settings: { label: "Measurement settings", href: "/admin#visits" },
  figures: {
    visitors: "Visitors",
    made: "Accounts made",
    week: "Active this week",
    waiting: "Waiting to be let in",
  },
  daily: { title: "Visitors, day by day", spark: "Each day", line: (n: number, days: number) => `${n} visitors over ${days} days` },
  funnel: {
    title: "The way in",
    steps: {
      visitors: "Visited",
      made: "Made an account",
      secured: "Secured it",
      admitted: "Let in",
      machine: "Added a machine",
      operation: "Ran a command",
    },
  },
  clients: { title: "Joined with", total: (n: number) => `${n} accounts` },
  signIns: { title: "Secured with", total: (n: number) => `${n} accounts` },
  devices: { title: "Devices", total: (n: number) => `${n} visitors` },
  pages: { title: "Pages most visited" },
  sources: { title: "Where they came from", referrer: "Referrer", campaign: "Campaign", views: "Views", none: "Nobody came from elsewhere yet." },
  empty: "Nothing yet in this range.",
  refusals: {
    not_found: "Only the people who run this hub see its numbers",
    not_from_this_hub: "Only from this hub's own pages",
    not_permitted: "Your role does not include the service's measurements",
    not_available: "Not available yet",
    invalid_request: "That range is not offered",
    issuer_unavailable: "The hub could not reach its store",
  } as Record<string, string>,
  ranges: [7, 30, 90] as const,
};
