// Every word Cloud Admin › Settings › DNS records shows (ui.md U8). The hosts, their records, the reasons,
// the provider's name and the one-line summary are the hub's (`dns_get`, `dns_fix`, from the DNS
// provider connected in Settings › Providers); these are the words around them. `refusals` is
// checked against the codes the two DNS endpoints declare.

import type { DnsAction, DnsChange, DnsRecord, DnsState, DnsStepKind, DomainNext } from "../../../../../api/generated/dns.ts";

/** A record as a person checks it against the provider's own dashboard: its type, its content, and
 * whether the provider's proxy answers in its place. */
function record(each: DnsRecord): string {
  return `${each.type} ${each.content} (${each.proxied ? "proxied" : "DNS only"})`;
}

const verbs: Record<DnsAction, string> = { create: "Add", update: "Change", delete: "Remove" };

/** One change of a fix, exactly: what it adds, changes from and to, or removes. */
function change(each: DnsChange): string {
  if (each.action === "update" && each.was) return `${verbs.update} ${record(each.was)} to ${record(each.record)}`;
  return `${verbs[each.action]} ${record(each.record)}`;
}

const plural = (n: number, one: string, many: string) => (n === 1 ? one : many);

export const dns = {
  title: "DNS records",
  summary: "Where each of your addresses points.",
  help: "Each address shows the record it should have and what your DNS provider holds now, and one action sets them right. Nothing else in your domain is touched.",
  loading: "Reading the DNS…",
  /** This page and the one where a DNS provider is connected. */
  paths: { here: "/cloud/settings/dns", providers: "/cloud/settings/providers" },
  record,
  change,

  /** What each of the service's hosts is for, by its role in the answer. */
  roles: {
    site: { name: "The public site", help: "What visitors and search engines read." },
    www: { name: "The public site, with www", help: "Visitors who type www. reach the same site." },
    app: { name: "The app", help: "Where customers sign in and work." },
    auth: { name: "Sign-in", help: "Where people sign in, and where Google and GitHub send them back." },
    mcp: { name: "The AI address", help: "Where AI apps connect." },
    api: { name: "The API", help: "Where programs call the service." },
    ops: { name: "The operations panel", help: "This panel, where you run the service." },
    spaces: {
      name: "Every customer's own address",
      help: "One record for all of them: each customer's space answers at its own name under this one the moment it is made.",
    },
  } as Record<string, { name: string; help: string }>,

  /** A host's state, as its badge says it. */
  states: { right: "Right", missing: "Missing", elsewhere: "Points elsewhere" } satisfies Record<DnsState, string>,
  unread: "Not read",

  /** The one line at the top. When the records were read, its words say what to do; otherwise the
   * hub's message says why they were not, and what to do. */
  read: {
    right: "Visitors, sign-in and AI apps reach this server at each of them.",
    change: (provider: string) => `Fix sets them right at ${provider}. Nothing else in your domain is touched.`,
  },
  status: {
    right: (of: number) => (of === 1 ? "The address points at this server" : `All ${of} addresses point at this server`),
    change: (wrong: number, of: number) => `${wrong} of ${of} ${plural(of, "address", "addresses")} ${plural(wrong, "needs", "need")} a change`,
    no_names: "This service has no domain yet",
    no_address: "The server's own address is not set",
    no_provider: "No DNS provider is connected",
    not_supported: "These records are set by hand",
    no_zone: "Your DNS provider does not hold this domain",
    refused: "Your DNS provider refused its key",
    failed: "Your DNS provider could not be read",
  },

  /** The next step a reading leads to, on this service. */
  next: {
    no_provider: "Connect a DNS provider",
    not_supported: "Open Providers",
    no_zone: "Open Providers",
    refused: "Connect it again",
  } as Record<string, string>,

  fixAll: (n: number) => plural(n, "Fix 1 address", `Fix ${n} addresses`),
  fixing: "Fixing…",
  check: "Check again",
  checking: "Checking…",

  provider: {
    title: "Where the records are kept",
    name: "DNS provider",
    none: "None connected",
    domain: "Domain",
    /** The provider's word for its zone's state; another word is shown as it is. */
    zoneStates: { active: "Active", pending: "Waiting for its nameservers", listed: "In the account" } as Record<string, string>,
    pending: (provider: string) =>
      `The domain's nameservers do not point at ${provider} yet, so ${provider} keeps these records but does not answer for them. Set the nameservers ${provider} gives you where the domain was bought; the change can take up to a day to be seen.`,
    address: "This server's address",
    unknown: "Not set",
    read: "Read",
    change: "Change in Providers",
  },

  hosts: {
    title: "Addresses",
    label: "The service's addresses",
    empty: "There are no addresses to keep: the service is reached at an IP address, not a name.",
    now: "Points at now",
    want: "Should point at",
    nothing: "Nothing",
    proxied: "Proxied",
    replaces: (host: string) =>
      `Fixing it replaces that record: ${host} moves to this server, and whatever answers there now is no longer reached at this name.`,
    fix: "Fix",
    fixLabel: (host: string) => `Fix ${host}`,
  },

  confirm: {
    title: (hosts: number) => plural(hosts, "Fix this address?", `Fix these ${hosts} addresses?`),
    description: (provider: string, zone: string) =>
      `At ${provider}, in ${zone}. Only these addresses' records change; nothing else in the domain is touched, and each change is recorded in the audit log.`,
    label: "What changes",
    replace: (host: string) => `Replace what ${host} points at now`,
    replaceHint: (why: string | null, host: string) => `${why ?? ""} Replacing it moves ${host} to this server.`.trim(),
    leftUnless: "Left as it is unless you choose to replace it.",
    go: (changes: number) => plural(changes, "Make 1 change", `Make ${changes} changes`),
    nothing: "Nothing changes until you choose to replace an address above.",
    cancel: "Cancel",
    close: "Close",
  },

  fixed: {
    changed: (n: number) => (n === 0 ? "Nothing was changed" : plural(n, "Made 1 change", `Made ${n} changes`)),
    recorded: "Each one is recorded in the audit log. The addresses below are as your DNS provider holds them now.",
    changedLabel: "Changes made",
    left: (n: number) => plural(n, "1 address was left as it was", `${n} addresses were left as they were`),
    leftLabel: "Addresses left as they were",
  },

  /** The fix's steps, as the hub says each one while it works; these are the words around them. */
  steps: {
    running: "Fixing, step by step",
    done: "What the fix did, step by step",
    label: "Each step of the fix",
    working: "Working on the next step…",
    kinds: {
      zone: "Finding the domain",
      read: "Reading an address",
      change: "Change",
      audit: "Recorded",
      left: "Left as it was",
      check: "Reading again",
    } satisfies Record<DnsStepKind, string>,
  },

  /** The "Your domain" card: who answers the domain's DNS and where it is registered (`dns_domain_get`);
   * the hosts, registrars, dates and the one paragraph are the hub's, these are the words around them. */
  domain: {
    title: (name: string) => `Your domain: ${name}`,
    titleLoading: "Your domain",
    loading: "Finding where your domain lives…",
    refused: "Where your domain lives could not be read",
    dnsAt: "DNS answered by",
    nameservers: "Nameservers",
    fromRegistry: "As the registry delegates it: this server could not ask DNS just now.",
    registeredAt: "Registered at",
    expires: "Registered until",
    notKnown: "Not known",
    whichOne: "Which one the service needs",
    states: { inUse: "Connected", sets: "Records set from here", byHand: "Set by hand for now", noApi: "No API the service reaches" },
    next: {
      ready: () => "Your domain's DNS is connected",
      connect: (host: string) => `Connect ${host} to set these records from here`,
      by_hand: (host: string) => `Set the records at ${host} by hand for now`,
      move_nameservers: () => "Move your domain's nameservers",
      elsewhere: () => "Your DNS provider does not answer this domain",
      register: () => "This domain is not registered yet",
      unknown: () => "Where this domain lives is not known yet",
    } satisfies Record<DomainNext, (host: string) => string>,
    connect: (host: string) => `Connect ${host} in Providers`,
    moves: {
      label: (to: string) => `Moving the domain to ${to}, step by step`,
      add: (to: string) => `Add the domain at ${to}: it gives you its nameservers.`,
      change: (at: string | null, to: string) => `Change the domain's nameservers ${at ? `at ${at}` : "where it is registered"} to the ones ${to} gave.`,
      connect: (to: string) => `Connect ${to} here, and the service sets its records.`,
    },
  },

  stale: {
    title: "Could not read the DNS again",
    body: (when: string) => `What is shown is as read at ${when}.`,
  },

  /** What each refusal the DNS endpoints declare says. */
  refusals: {
    not_found: { title: "DNS is not managed on this service" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    sign_in_required: { title: "Sign in again to see the DNS" },
    not_permitted: { title: "Your role cannot do this" },
    issuer_unavailable: { title: "The service could not answer just now" },
    invalid_request: { title: "That was not understood" },
    unknown_host: { title: "That is not one of the service's addresses" },
    dns_no_names: { title: "This service has no domain yet" },
    dns_no_address: { title: "The server's own address is not set" },
    dns_no_provider: { title: "No DNS provider is connected" },
    dns_not_supported: { title: "These records are set by hand" },
    dns_no_zone: { title: "Your DNS provider does not hold this domain" },
    dns_refused: { title: "Your DNS provider refused" },
    dns_failed: { title: "Your DNS provider could not finish" },
  } as Record<string, { title: string }>,
};
