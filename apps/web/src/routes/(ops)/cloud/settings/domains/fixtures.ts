// What `hosts_list` and its changes answer, shaped exactly as the generated types (`HostsAnswer`,
// `HostsChanged`), for the stories and tests of Settings › Domains: a service installed on
// example.com with its parts on names of their own, its server at 203.0.113.7, opened on the
// server's address; Cloud Admin's own name not proven yet (its certificate failed), the rest
// proven; and a name added here with any ending.

import type { HostView, HostsAnswer, HostsChanged, PartView } from "../../../../../api/generated/hosts.ts";

/** The browser's clock when each fixture was read: 2026-12-21 15:00 UTC. */
export const NOW = 1_797_865_200;
export const IPV4 = "203.0.113.7";

const name = (over: Partial<HostView> & Pick<HostView, "name">): HostView => ({
  kind: "name",
  part: null,
  source: "install",
  dns: "here",
  certificate: "valid",
  proven: false,
  message: null,
  checked_at: NOW - 120,
  here: false,
  ...over,
});

const part = (key: string, path: string, own: string | null, proven: boolean): PartView => ({
  part: key,
  path,
  name: own,
  proven,
  url: proven && own ? `https://${own}` : `https://${IPV4}`,
});

export const names: HostView[] = [
  name({ name: "example.com", part: "site", proven: true }),
  name({ name: "app.example.com", part: "app", proven: true }),
  name({ name: "auth.example.com", part: "auth", proven: true }),
  name({ name: "mcp.example.com", part: "mcp", proven: true }),
  name({ name: "api.example.com", part: "api", proven: true }),
  name({
    name: "ops.example.com",
    part: "ops",
    certificate: "failed",
    message: "no answer over HTTPS: the edge has no certificate for it yet",
  }),
  name({ name: "www.example.com" }),
  name({ name: IPV4, kind: "address", certificate: "valid", here: true }),
  name({ name: "whatever-it-becomes.sh", source: "admin", dns: "unchecked", certificate: "unchecked", checked_at: null }),
];

/** Opened on the server's address, by an operator. */
export const listed: HostsAnswer = {
  names,
  parts: [
    part("site", "/", "example.com", true),
    part("app", "/app", "app.example.com", true),
    part("auth", "/auth", "auth.example.com", true),
    part("mcp", "/mcp", "mcp.example.com", true),
    part("api", "/api", "api.example.com", true),
    part("ops", "/ops", "ops.example.com", false),
  ],
  ipv4: IPV4,
  ipv6: null,
  space_domains: 2,
  can_change: true,
};

/** A fresh install reached at its address alone: every part there, no name of its own. */
export const addressOnly: HostsAnswer = {
  names: [name({ name: IPV4, kind: "address", certificate: "untrusted", message: "its certificate is one browsers do not trust", here: true })],
  parts: [
    part("site", "/", null, false),
    part("app", "/app", null, false),
    part("auth", "/auth", null, false),
    part("mcp", "/mcp", null, false),
    part("api", "/api", null, false),
    part("ops", "/ops", null, false),
  ],
  ipv4: IPV4,
  ipv6: null,
  space_domains: 0,
  can_change: true,
};

/** Staff whose role reads the service and changes none of it. */
export const staffSees: HostsAnswer = { ...listed, can_change: false };

/** What adding a name answered. */
export const added: HostsChanged = {
  recorded: "panel.example.sh: ops at its root (moved from ops.example.com)",
  hosts: {
    ...listed,
    names: [...names.filter((each) => each.name !== "ops.example.com"), name({ name: "ops.example.com" }), name({ name: "panel.example.sh", part: "ops", source: "admin", dns: "unchecked", certificate: "unchecked", checked_at: null })],
  },
};
