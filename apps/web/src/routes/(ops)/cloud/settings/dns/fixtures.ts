// What `dns_get` and `dns_fix` answer, shaped exactly as the generated types (`DnsAnswer`,
// `DnsFixed`), for the stories and tests of Settings › DNS: a service on example.com whose server
// is 203.0.113.7, its DNS at Cloudflare. `byHand` is the zone the hub's own answer test reads
// (`apps/hub/src/deployment/dns/tests/answer.rs`, `by_hand`), with its plan, its reasons and its summary as
// `dns::plan::judge` and `dns::service::summary` word them; the fixes are those its fix tests make
// (`tests/fix.rs`). The other readings carry the hub's messages for each (`dns::service::read`).

import type { DnsAnswer, DnsChange, DnsFixed, DnsHost, DnsProviderInUse, DnsRecord, DnsStep } from "../../../../../api/generated/dns.ts";
import type { DomainAnswer, DomainDns, DomainHost, DomainLink, DomainMove, DomainRegistrar, DomainRegistration } from "../../../../../api/generated/dns.ts";

/** The browser's clock when each fixture was read: 2026-12-21 15:00 UTC. */
export const NOW = 1_797_865_200;

export const IPV4 = "203.0.113.7";
export const IPV6 = "2001:db8::7";

/** The service's hosts, in the order the hub lists them, with what each is for. */
export const HOSTS: Array<[role: string, host: string]> = [
  ["site", "example.com"],
  ["www", "www.example.com"],
  ["app", "app.example.com"],
  ["auth", "auth.example.com"],
  ["mcp", "mcp.example.com"],
  ["api", "api.example.com"],
  ["ops", "ops.example.com"],
];

const a = (content: string, proxied = false): DnsRecord => ({ type: "A", content, proxied });
const aaaa = (content: string): DnsRecord => ({ type: "AAAA", content, proxied: false });
const cname = (content: string, proxied: boolean): DnsRecord => ({ type: "CNAME", content, proxied });

const create = (record: DnsRecord): DnsChange => ({ action: "create", record, was: null, replaces: false });
const update = (was: DnsRecord, record: DnsRecord): DnsChange => ({ action: "update", record, was, replaces: was.proxied });
const remove = (record: DnsRecord): DnsChange => ({ action: "delete", record, was: null, replaces: true });

const want = [a(IPV4)];

/** A host exactly right. */
const right = (role: string, host: string, records = want): DnsHost => ({
  host,
  role,
  state: "right",
  now: records,
  want: records,
  plan: [],
  needs_replace: false,
  why: null,
});

/** A host with no address record. */
const missing = (role: string, host: string): DnsHost => ({
  host,
  role,
  state: "missing",
  now: [],
  want,
  plan: [create(a(IPV4))],
  needs_replace: false,
  why: "It has no A record.",
});

/** A host the provider was not read for: what it should have, to set by hand or once read. */
const unread = (role: string, host: string, records = want): DnsHost => ({
  host,
  role,
  state: null,
  now: [],
  want: records,
  plan: [],
  needs_replace: false,
  why: null,
});

/** The app a proxied CNAME to a preview: the hub's answer test's case of a name another server holds. */
const appCname: DnsHost = {
  host: "app.example.com",
  role: "app",
  state: "elsewhere",
  now: [cname("preview.example.net", true)],
  want,
  plan: [remove(cname("preview.example.net", true)), create(a(IPV4))],
  needs_replace: true,
  why: "It is a CNAME to preview.example.net, proxied.",
};

/** Sign-in at another server's address, DNS only: updated in place. */
const authElsewhere: DnsHost = {
  host: "auth.example.com",
  role: "auth",
  state: "elsewhere",
  now: [a("198.51.100.4")],
  want,
  plan: [update(a("198.51.100.4"), a(IPV4))],
  needs_replace: false,
  why: "Its A record points at 198.51.100.4.",
};

/** MCP at this server, but proxied: the provider's edge answers in its place. */
const mcpProxied: DnsHost = {
  host: "mcp.example.com",
  role: "mcp",
  state: "elsewhere",
  now: [a(IPV4, true)],
  want,
  plan: [update(a(IPV4, true), a(IPV4))],
  needs_replace: true,
  why: `Its A record ${IPV4} is proxied, so the provider's edge answers in place of this server.`,
};

/** The app on another hub's address, proxied: the service as it stood on 2026-12-21. */
const appOtherHub: DnsHost = {
  host: "app.example.com",
  role: "app",
  state: "elsewhere",
  now: [a("198.51.100.20", true)],
  want,
  plan: [update(a("198.51.100.20", true), a(IPV4))],
  needs_replace: true,
  why: "Its A record 198.51.100.20 is proxied, so the provider's edge answers in place of this server.",
};

export const cloudflare: DnsProviderInUse = {
  account: "prv-01JG7Q3M2C8V4K9X5T6B0N1R2D",
  provider: "cloudflare",
  provider_name: "Cloudflare",
  label: "Cloudflare",
  sets_records: true,
};

const porkbun: DnsProviderInUse = {
  account: "prv-01JG7Q5W8E3R6T1Y4U7I0O2P9A",
  provider: "porkbun",
  provider_name: "Porkbun",
  label: "Porkbun",
  sets_records: false,
};

const read = (hosts: DnsHost[], message: string): DnsAnswer => ({
  reading: "read",
  message,
  provider: cloudflare,
  address: { ipv4: IPV4, ipv6: null },
  zone: { name: "example.com", status: "active" },
  hosts,
  can_change: true,
});

/** Every host points at this server, DNS only. */
export const allRight: DnsAnswer = read(
  HOSTS.map(([role, host]) => right(role, host)),
  "Every host points at this server, DNS only, in Cloudflare's zone example.com.",
);

/** The zone as an operator left it by hand (the hub's answer test): the site and the API right, www and the panel missing,
 * the app a proxied CNAME, sign-in at another server, MCP proxied. */
export const byHand: DnsAnswer = read(
  [
    right("site", "example.com"),
    missing("www", "www.example.com"),
    appCname,
    authElsewhere,
    mcpProxied,
    right("api", "api.example.com"),
    missing("ops", "ops.example.com"),
  ],
  "5 of 7 hosts need a change in Cloudflare's zone example.com.",
);

/** A hosted service whose customers' spaces answer under hub.example.com: every host right, and the
 * one wildcard their addresses need not set yet. */
export const hostedSpaces: DnsAnswer = read(
  [...HOSTS.map(([role, host]) => right(role, host)), missing("spaces", "*.hub.example.com")],
  "1 of 8 hosts need a change in Cloudflare's zone example.com.",
);

/** Every host right but the app, which another hub answers through Cloudflare's proxy. */
export const appElsewhere: DnsAnswer = read(
  HOSTS.map(([role, host]) => (role === "app" ? appOtherHub : right(role, host))),
  "1 of 7 hosts need a change in Cloudflare's zone example.com.",
);

/** A new zone, nothing in it yet, on a server with an IPv6 address too. */
export const freshZone: DnsAnswer = {
  ...read(
    HOSTS.map(([role, host]) => ({
      host,
      role,
      state: "missing",
      now: [],
      want: [a(IPV4), aaaa(IPV6)],
      plan: [create(a(IPV4)), create(aaaa(IPV6))],
      needs_replace: false,
      why: "It has no A record; it has no AAAA record.",
    })),
    "7 of 7 hosts need a change in Cloudflare's zone example.com.",
  ),
  address: { ipv4: IPV4, ipv6: IPV6 },
};

/** Every host right, in a zone whose nameservers do not point at Cloudflare yet. */
export const pending: DnsAnswer = {
  ...allRight,
  zone: { name: "example.com", status: "pending" },
  message:
    "Every host points at this server, DNS only, in Cloudflare's zone example.com. Cloudflare says the zone is pending: its records are not answered until the domain's nameservers point at Cloudflare.",
};

/** As staff see it: read, not changed. */
export const staffSees: DnsAnswer = { ...byHand, can_change: false };

/** The answer when the provider was not read, with `reading` and its message. */
const notRead = (reading: DnsAnswer["reading"], message: string, more: Partial<DnsAnswer> = {}): DnsAnswer => ({
  reading,
  message,
  provider: cloudflare,
  address: { ipv4: IPV4, ipv6: null },
  zone: null,
  hosts: HOSTS.map(([role, host]) => unread(role, host)),
  can_change: true,
  ...more,
});

/** No DNS provider connected yet. */
export const noProvider: DnsAnswer = notRead(
  "no_provider",
  `No DNS provider is in use. Connect one in Cloud Admin › Settings › Providers (on the server: devagotchi hub providers connect cloudflare), or set each host's records by hand where the domain's DNS is answered: an A record to ${IPV4}, DNS only.`,
  { provider: null },
);

/** Cloudflare connected, but no zone for the domain that its token reaches. */
export const noZone: DnsAnswer = notRead(
  "no_zone",
  "Cloudflare holds no zone for example.com that the Cloudflare account reaches. Add the domain to Cloudflare (its nameservers then point there), or connect a token limited to it.",
);

/** Cloudflare refused the token. */
export const tokenRefused: DnsAnswer = notRead(
  "refused",
  'Cloudflare refused the token (403 Forbidden: 9109 Invalid access token). Make one from the "Edit zone DNS" template with Zone › Zone › Read added, limited to the domain, at dash.cloudflare.com/profile/api-tokens, and connect it again. Listing its zones takes Zone › Zone › Read beside Zone › DNS › Edit.',
);

/** Cloudflare could not be reached. */
export const unreachable: DnsAnswer = notRead("failed", "Cloudflare answered 503 Service Unavailable.");

/** A provider the hub cannot set records at yet: each host's records to set there by hand. */
export const byHandOnly: DnsAnswer = notRead(
  "not_supported",
  "The hub cannot set Porkbun's records yet. Set each host's records there by hand, DNS only (not proxied), as listed.",
  { provider: porkbun },
);

/** The server's public address is not set where the hub is deployed. */
export const noAddress: DnsAnswer = notRead(
  "no_address",
  "The server's public IPv4 address is not set, so the hub does not know where its hosts point. Set DEVAGOTCHI_HUB_PUBLIC_IPV4 where the hub is deployed (install.sh --ip ADDRESS) and restart it.",
  { address: { ipv4: null, ipv6: null }, hosts: HOSTS.map(([role, host]) => unread(role, host, [])) },
);

/** A hub reached at an IP address: no names to keep. */
export const noNames: DnsAnswer = notRead(
  "no_names",
  `This hub is reached at https://${IPV4}, which is no name: there are no DNS records to keep. Give it a domain first (install.sh --domain).`,
  { hosts: [] },
);

// The steps a fix takes, in the hub's words (`dns::act`): the zone found, each host read, each
// change and its entry in the audit log, each host left, and the read again.
const described = (record: DnsRecord) => `${record.type} ${record.content}${record.proxied ? " (proxied)" : ""}`;
const step = (kind: DnsStep["kind"], words: string, host: string | null = null, outcome: DnsStep["outcome"] = "done"): DnsStep => ({
  kind,
  host,
  outcome,
  words,
});

/** Finding the zone and reading each of `answer`'s hosts, as a fix starts. */
export function readSteps(answer: DnsAnswer): DnsStep[] {
  return [
    step("zone", "Found the zone example.com at Cloudflare, answering for the domain."),
    ...answer.hosts.map((host) => {
      const now = host.now.length === 0 ? "no address records" : host.now.map(described).join(", ");
      const verdict = host.why === null ? "it is right" : `it needs a change. ${host.why}`;
      return step("read", `Read ${host.host}: ${now}; ${verdict}`, host.host);
    }),
  ];
}

/** One change made at Cloudflare and its entry in the audit log. */
function made(host: string, change: DnsChange): DnsStep[] {
  const words = {
    create: `Added ${described(change.record)}`,
    update: `Changed ${change.was ? described(change.was) : ""} to ${described(change.record)}`,
    delete: `Removed ${described(change.record)}`,
  }[change.action];
  return [step("change", `${words} at ${host}, at Cloudflare.`, host), step("audit", `Recorded in the audit log as dns.${change.action}.`, host)];
}

const leftAlone = (host: string) => step("left", `Left ${host} as it is: replacing what it points at was not chosen.`, host, "skipped");

/** `byHand` fixed with the app and MCP chosen for replacing: every host right after. */
export const fixedAll: DnsFixed = {
  changed: [
    { host: "www.example.com", change: create(a(IPV4)) },
    { host: "app.example.com", change: remove(cname("preview.example.net", true)) },
    { host: "app.example.com", change: create(a(IPV4)) },
    { host: "auth.example.com", change: update(a("198.51.100.4"), a(IPV4)) },
    { host: "mcp.example.com", change: update(a(IPV4, true), a(IPV4)) },
    { host: "ops.example.com", change: create(a(IPV4)) },
  ],
  left: [],
  steps: [],
  answer: allRight,
};
fixedAll.steps = [
  ...readSteps(byHand),
  ...fixedAll.changed.flatMap((done) => made(done.host, done.change)),
  step("check", "Read the records again: Every host points at this server, DNS only, in Cloudflare's zone example.com."),
];

/** A fix of `byHand` part-way: the zone found, every host read, and the first change made. */
export const fixingSoFar: DnsStep[] = [...readSteps(byHand), ...made("www.example.com", create(a(IPV4)))];

/** A fix of `byHand` refused part-way: Cloudflare refused the second change. */
export const refusedSteps: DnsStep[] = [
  ...fixingSoFar,
  step(
    "change",
    "Could not update A 198.51.100.4 to A 203.0.113.7 at auth.example.com: Cloudflare answered 400 Bad Request: 1004 DNS Validation Error.",
    "auth.example.com",
    "failed",
  ),
];

/** `byHand` fixed with nothing chosen for replacing: the app and MCP left as they were (the hub's fix test). */
export const fixedLeft: DnsFixed = {
  changed: [
    { host: "www.example.com", change: create(a(IPV4)) },
    { host: "auth.example.com", change: update(a("198.51.100.4"), a(IPV4)) },
    { host: "ops.example.com", change: create(a(IPV4)) },
  ],
  left: [
    {
      host: "app.example.com",
      why: "It is a CNAME to preview.example.net, proxied. It was left as it is: replacing it moves app.example.com to this server, and was not chosen.",
    },
    {
      host: "mcp.example.com",
      why: `Its A record ${IPV4} is proxied, so the provider's edge answers in place of this server. It was left as it is: replacing it moves mcp.example.com to this server, and was not chosen.`,
    },
  ],
  steps: [
    ...readSteps(byHand),
    ...made("www.example.com", create(a(IPV4))),
    leftAlone("app.example.com"),
    ...made("auth.example.com", update(a("198.51.100.4"), a(IPV4))),
    leftAlone("mcp.example.com"),
    ...made("ops.example.com", create(a(IPV4))),
    step("check", "Read the records again: 2 of 7 hosts need a change in Cloudflare's zone example.com."),
  ],
  answer: read(
    [
      right("site", "example.com"),
      right("www", "www.example.com"),
      appCname,
      right("auth", "auth.example.com"),
      mcpProxied,
      right("api", "api.example.com"),
      right("ops", "ops.example.com"),
    ],
    "2 of 7 hosts need a change in Cloudflare's zone example.com.",
  ),
};

// What `dns_domain_get` answers for example.com, as `dns::domain::service::judge` words it (its
// tests, `apps/hub/src/deployment/dns/tests/domain.rs`): on Cloudflare, registered at GoDaddy.
const CF_NS = ["anna.ns.cloudflare.com", "bob.ns.cloudflare.com"];
const godaddy: DomainRegistrar = {
  name: "GoDaddy.com, LLC",
  iana_id: 146,
  entry: "godaddy",
  dns: "godaddy",
  nameservers: { url: "https://dcc.godaddy.com/control/portfolio", label: "Domain Portfolio › the domain › DNS › Nameservers › Change Nameservers, then Save" },
};
const registered = (registrar: DomainRegistrar, nameservers: string[], expires = "2027-03-04T10:00:00Z"): DomainRegistration => ({
  reading: "read",
  domain: "example.com",
  registrar,
  status: ["client transfer prohibited", "active"],
  registered: "2019-03-04T10:00:00Z",
  expires,
  nameservers,
  source: "https://rdap.verisign.com/com/v1/domain/example.com",
  message: "",
});
const onCloudflare = (in_use: boolean): DomainHost => ({
  provider: "cloudflare",
  name: "Cloudflare",
  adapter: true,
  sets_records: true,
  in_use,
  connect: {
    url: "https://dash.cloudflare.com/profile/api-tokens?permissionGroupKeys=%5B%7B%22key%22%3A%22dns%22%2C%22type%22%3A%22edit%22%7D%2C%7B%22key%22%3A%22zone%22%2C%22type%22%3A%22read%22%7D%5D&accountId=%2A&zoneId=all&name=DNS%20for%20example.com",
    label: "Create Token with DNS Edit and Zone Read filled in: set Zone Resources to this domain only",
  },
  registrar: null,
});
const dnsOf = (host: DomainHost, nameservers: string[]): DomainDns => ({ reading: "read", zone: "example.com", nameservers, from: "resolver", host, message: "" });
const toCloudflare = (registrar: string | null, change_at: DomainLink | null): DomainMove => ({
  to: "cloudflare",
  to_name: "Cloudflare",
  add: {
    url: "https://dash.cloudflare.com/?to=/:account/domains/overview",
    label: "Domains › Onboard a domain: Cloudflare then assigns the two nameservers to set at the registrar",
  },
  connect: onCloudflare(false).connect,
  change_at,
  registrar,
});
const WHY =
  "The hub needs Cloudflare, not GoDaddy.com, LLC: Cloudflare answers the domain's DNS, so the records the service needs are set there. GoDaddy.com, LLC holds the registration and says which nameservers answer; a change at GoDaddy.com, LLC moves where DNS is answered, not the records themselves.";
const SAID = "example.com's DNS is answered by Cloudflare (anna.ns.cloudflare.com, bob.ns.cloudflare.com). It is registered at GoDaddy.com, LLC, until 2027-03-04.";

/** On Cloudflare, not yet connected. */
export const domainConnect: DomainAnswer = {
  name: "example.com",
  dns: dnsOf(onCloudflare(false), CF_NS),
  registration: registered(godaddy, CF_NS),
  next: "connect",
  message: `${SAID} Connect Cloudflare in Providers, and the hub sets its records.`,
  why_dns_host: WHY,
  moving: null,
};
/** On Cloudflare, the provider in use. */
export const domainReady: DomainAnswer = {
  ...domainConnect,
  dns: dnsOf(onCloudflare(true), CF_NS),
  next: "ready",
  message: `${SAID} Cloudflare is the DNS provider in use, and the hub sets its records.`,
};
/** On Squarespace's own DNS, registered there: the nameservers move to Cloudflare. */
const squarespace: DomainRegistrar = {
  name: "Squarespace Domains II LLC",
  iana_id: 895,
  entry: "squarespace",
  dns: null,
  nameservers: { url: "https://account.squarespace.com/domains", label: "The domain › DNS › Domain Nameservers › Use Custom Nameservers (DNSSEC is turned off), then Save" },
};
const SQ_NS = ["ns1.squarespacedns.com", "ns2.squarespacedns.com"];
export const domainMove: DomainAnswer = {
  name: "example.com",
  dns: dnsOf({ provider: null, name: "Squarespace Domains", adapter: false, sets_records: false, in_use: false, connect: null, registrar: "squarespace" }, SQ_NS),
  registration: registered(squarespace, SQ_NS),
  next: "move_nameservers",
  message:
    "example.com's DNS is answered by Squarespace Domains (ns1.squarespacedns.com, ns2.squarespacedns.com). It is registered at Squarespace Domains II LLC, until 2027-03-04. The hub cannot set records at Squarespace Domains: add example.com to Cloudflare, then change its nameservers at Squarespace Domains II LLC to the ones Cloudflare gives.",
  why_dns_host: null,
  moving: toCloudflare("Squarespace Domains II LLC", squarespace.nameservers),
};
/** On Porkbun, its adapter not yet proven here: by hand, or move to Cloudflare. */
const PB_NS = ["curitiba.ns.porkbun.com", "fortaleza.ns.porkbun.com"];
export const domainByHand: DomainAnswer = {
  name: "example.com",
  dns: dnsOf({ provider: "porkbun", name: "Porkbun", adapter: true, sets_records: false, in_use: false, connect: null, registrar: null }, PB_NS),
  registration: registered(
    {
      name: "Porkbun LLC",
      iana_id: 1861,
      entry: "porkbun",
      dns: "porkbun",
      nameservers: { url: "https://porkbun.com", label: "Account › Domain Management › the domain's Details › Nameservers (edit) › Save Nameservers" },
    },
    PB_NS,
    "2027-01-10T00:00:00Z",
  ),
  next: "by_hand",
  message:
    "example.com's DNS is answered by Porkbun (curitiba.ns.porkbun.com, fortaleza.ns.porkbun.com). It is registered at Porkbun LLC, until 2027-01-10. It expires within thirty days: renew it at Porkbun LLC. The hub cannot set Porkbun's records on this server yet: set them there by hand, or point the nameservers at Cloudflare.",
  why_dns_host: null,
  moving: toCloudflare("Porkbun LLC", { url: "https://porkbun.com", label: "Account › Domain Management › the domain's Details › Nameservers (edit) › Save Nameservers" }),
};
/** Porkbun in use, while Cloudflare answers the domain. */
export const domainElsewhere: DomainAnswer = {
  ...domainConnect,
  next: "elsewhere",
  message: `${SAID} The DNS provider in use is Porkbun, but Cloudflare answers the domain: records set at Porkbun are not seen. Connect Cloudflare instead, or point the nameservers at Porkbun.`,
};
/** Nothing answers for it, and the registry holds no registration. */
export const domainRegister: DomainAnswer = {
  name: "example.com",
  dns: { reading: "not_found", zone: null, nameservers: [], from: null, host: null, message: "No nameserver answers for example.com or any domain above it." },
  registration: { ...registered(godaddy, []), reading: "not_found", domain: null, registrar: null, status: [], registered: null, expires: null, source: null, message: "The registry's RDAP service (https://rdap.verisign.com/com/v1/) holds no registration of it." },
  next: "register",
  message:
    "No nameserver answers for example.com or any domain above it. The registry's RDAP service (https://rdap.verisign.com/com/v1/) holds no registration of it. Register example.com, or check its spelling: nothing answers for it yet.",
  why_dns_host: null,
  moving: null,
};
