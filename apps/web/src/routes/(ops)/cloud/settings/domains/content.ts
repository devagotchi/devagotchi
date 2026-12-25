// Every word Cloud Admin › Settings › Domains shows (ui.md U8). The names, their parts, what each
// check found and where each part is reached are the hub's (`hosts_list`, `hosts_add`,
// `hosts_check`, `hosts_remove`; ADR 0011); these are the words around them. `refusals` is checked
// against the codes the four endpoints declare.

import type { CertificateProof, DnsProof, NameSource } from "../../../../../api/generated/hosts.ts";

const plural = (n: number, one: string, many: string) => (n === 1 ? one : many);

export const domains = {
  title: "Domains",
  summary: "Every name this service answers to, and the server's own address.",
  /** The status: how many of the parts have a proven name of their own. */
  status: (owned: number, of: number) =>
    owned === 0 ? "Every part on every name" : `${owned} of ${of} ${plural(of, "part", "parts")} on a name of ${plural(owned, "its", "their")} own`,
  /** How this works, folded away. */
  help: [
    "Each part answers under its path on every name here: the site at /, the app at /app, sign-in at /auth, the AI address at /mcp, the API at /api and this panel at /ops. A name given a part opens that part at its root.",
    "A part's pages go to its own name only once that name is proven: its certificate is one browsers trust, and its DNS points here. Until then, and if it stops being so, the path on the name a person used serves it. The AI address and the API always answer where they are asked.",
    "Each name keeps its own sessions: signing in on one does not sign you in on another. Passkeys work only on the service's own domain and the names under it; on the IP address and on other names, people sign in with a password.",
    "The server's public IP address answers over HTTPS with Let's Encrypt's short-lived certificate for an IP address, renewed every few days. Where Let's Encrypt cannot give one (a private address, or its limits reached), a browser on the IP gets no secure connection at all; use a name.",
  ],
  loading: "Reading the service's names…",
  paths: { here: "/cloud/settings/domains" },

  /** Each part, by its name in the answer. */
  parts: {
    site: { name: "The public site", help: "What visitors and search engines read." },
    app: { name: "The app", help: "Where customers sign in and work." },
    auth: { name: "Sign-in", help: "Where AI apps ask for consent." },
    mcp: { name: "The AI address", help: "Where AI apps connect." },
    api: { name: "The API", help: "Where programs call the service." },
    ops: { name: "Cloud Admin", help: "This panel, where you run the service." },
  } as Record<string, { name: string; help: string }>,

  where: {
    title: "Where each part is reached",
    description: "From the name this page is open on. A part goes to its own name only once that name is proven.",
    path: (path: string) => `at ${path} on every name`,
    own: (name: string) => `its own name ${name}`,
    none: "no name of its own",
    proven: "Gets its visitors",
    waiting: "Not proven yet: visitors stay where they are",
  },

  list: {
    title: "The service's names",
    caption: "Every name and address this service answers to",
    columns: { name: "Name", part: "At its root", dns: "DNS", certificate: "Certificate", actions: "Actions" },
    everyPart: "Every part under its path",
    here: "This page is open here",
    address: "Address",
    spaces: (n: number) =>
      n === 0 ? "No space has a domain of its own yet." : `${n} ${plural(n, "space has", "spaces have")} a domain of its own (each on its own address page).`,
    checked: (time: string) => `Checked ${time}`,
    never: "Not checked yet",
    check: "Check now",
    checking: "Checking…",
    remove: "Remove",
    removing: "Removing…",
  },

  source: { install: "From the install", admin: "Added here" } satisfies Record<NameSource, string>,

  dns: {
    unchecked: "Not checked yet",
    here: "Points here",
    elsewhere: "Points elsewhere",
    missing: "No address record",
    unknown: "Not checked: the server's address is not set",
  } satisfies Record<DnsProof, string>,

  certificate: {
    unchecked: "Not checked yet",
    valid: "Trusted",
    untrusted: "Not trusted: browsers warn",
    failed: "No answer over HTTPS",
  } satisfies Record<CertificateProof, string>,

  add: {
    title: "Add a name",
    description:
      "Point the name's DNS at this server first (an A record to its address). It is checked at once, and gets its certificate on its first visit.",
    name: "Name",
    nameHint: "Any name, any ending (example.sh, hub.example.com), or an IP address.",
    part: "What it opens at its root",
    partHint: "A part another name holds moves to this one.",
    /** The page's main action, which opens the form. */
    open: "Add a name",
    submit: "Add",
    adding: "Adding…",
    cancel: "Cancel",
  },

  removeConfirm: {
    title: (name: string) => `Remove ${name}?`,
    body: "The service stops answering on it. Its part, if it had one, answers on every other name under its path.",
    confirm: "Remove it",
    cancel: "Keep it",
  },

  recorded: "Done",

  /** Each refusal the Domains endpoints declare, by its code: a title over the hub's words. */
  refusals: {
    not_found: { title: "Domains are not managed on this service" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    sign_in_required: { title: "Sign in again to see the service's names" },
    not_permitted: { title: "Your role cannot do this" },
    issuer_unavailable: { title: "The service could not answer just now" },
    invalid_request: { title: "That was not understood" },
    invalid_name: { title: "That is not a name or an address" },
    invalid_part: { title: "That is not a part of the service" },
    address_takes_no_part: { title: "An address serves every part" },
    name_is_a_space_address: { title: "That name is a space's address" },
    name_is_a_space_domain: { title: "That name is a space's own domain" },
    name_not_found: { title: "That name is not on the list" },
    name_from_install: { title: "That name comes from the install" },
    name_in_use: { title: "This page is open on that name" },
  } as Record<string, { title: string } | undefined>,
};
