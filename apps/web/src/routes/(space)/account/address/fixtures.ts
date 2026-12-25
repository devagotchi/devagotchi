// The answers the /account/address screen's stories and tests show, typed against the generated
// tenancy types: a change to the Rust shape stops these from compiling. They are shaped as
// `tenancy/address/service.rs` writes them, with made-up names and documentation addresses.

import { ApiError } from "../../../../api/call.ts";
import type { AddressAnswer, DomainRecord, DomainView } from "../../../../api/generated/tenancy.ts";

const token = "4f9a0c2e7b1d8e3f6a5c9b0d2e4f6a8c";

const txt: DomainRecord = {
  purpose: "ownership",
  type: "TXT",
  name: "_hub-verify.spare-domain.com",
  value: token,
  state: "unchecked",
  found: [],
};
const a: DomainRecord = { purpose: "address", type: "A", name: "spare-domain.com", value: "203.0.113.7", state: "unchecked", found: [] };

/** A domain just added: both records to set, nothing checked yet. */
export const waiting: DomainView = {
  domain: "spare-domain.com",
  live: false,
  replaces: null,
  records: [txt, a],
  checked_at: null,
  message: null,
};

/** The same domain checked: its TXT not there yet, its A still at the old site. */
export const checking: DomainView = {
  ...waiting,
  records: [
    { ...txt, state: "missing" },
    { ...a, state: "wrong", found: ["198.51.100.4"] },
  ],
  checked_at: "2026-12-21T10:15:00Z",
  message:
    "The TXT record at _hub-verify.spare-domain.com is not there yet. spare-domain.com points at 198.51.100.4, not at this service: set its A record to 203.0.113.7. DNS can take a few minutes to show a new record.",
};

/** Both records right: the domain opens the space. */
export const liveDomain: DomainView = {
  ...waiting,
  live: true,
  records: waiting.records.map((record) => ({ ...record, state: "right", found: [record.value] })),
  checked_at: "2026-12-21T10:20:00Z",
  message: "Both records check out: spare-domain.com opens your space.",
};

const base: AddressAnswer = {
  addresses: [{ host: "quiet-falcon-17.hub.example.net", kind: "random", mcp: "https://quiet-falcon-17.hub.example.net/mcp" }],
  username: { state: "open", held: null, suffixes: ["hub.example.net", "hub.example.org"], plans: null },
  domains: { state: "open", plans: null, limit: 1, domains: [], connections: [] },
};

/** A paid space with nothing of its own yet. */
export const open: AddressAnswer = base;

/** A free space: a username and a domain come with a paid plan. */
export const free: AddressAnswer = {
  ...base,
  username: { ...base.username, state: "paid", plans: "/pricing" },
  domains: { ...base.domains, state: "paid", plans: "/pricing", limit: 0 },
};

/** A hub where a space's own domain is not finished yet (its release flag is off). */
export const notYet: AddressAnswer = {
  ...base,
  domains: { ...base.domains, state: "not_available", limit: null },
};

/** A domain waiting, its last check said why, with a Cloudflare connection to set it. */
export const pending: AddressAnswer = {
  ...base,
  domains: { ...base.domains, state: "full", domains: [checking], connections: [{ name: "cf", provider: "Cloudflare" }] },
};

/** The domain live, and the space's username. */
export const done: AddressAnswer = {
  addresses: [
    ...base.addresses,
    { host: "sam.hub.example.net", kind: "username", mcp: "https://sam.hub.example.net/mcp" },
    { host: "spare-domain.com", kind: "custom", mcp: "https://spare-domain.com/mcp" },
  ],
  username: { ...base.username, state: "full", held: "sam.hub.example.net" },
  domains: { ...base.domains, state: "full", domains: [liveDomain] },
};

export const signIn = new ApiError(
  "sign_in_required",
  "Sign in to see and change your address.",
  "/auth/login?return_to=%2Faccount%2Faddress",
  401,
);

export const unavailable = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);

export const inTheWay = new ApiError(
  "records_in_the_way",
  "Its A record points at 198.51.100.4. spare-domain.com points somewhere already. Let the hub replace those records, or change them at Cloudflare yourself.",
  "/account/address",
  409,
);

export const invalidDomain = new ApiError(
  "invalid_domain",
  "\"spare\" is not a domain: write it like example.com or hub.example.com.",
  "/account/address",
  400,
);
