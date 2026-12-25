// Cloud Admin, Settings: the service's own settings, the providers it runs on, its domain's DNS
// records, the names it answers to (Domains, ADR 0011), its updates and its feature flags (Flags,
// ADR 0027's 0027-i: read with service:read, changed with settings:manage) and Email (how the
// service sends its mail and whether it arrives: read with service:read, changed with
// settings:manage, its records set with service:manage), Database (the database and what its vault
// keeps, never a value: read with service:read; POA&M 211), Sign-up fields (which fields each kind of
// account is asked: read with service:read, changed with settings:manage; POA&M 325) (pages of the
// app), then what is still
// only on the hub's settings page, which the engine serves (`/admin`), at the part each link
// names: sign-in providers, measurements, and the rest (commercial-launch 4.5 moves each into the
// app).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Settings",
  order: 90,
  icon: "gear",
  access: "settings:manage",
  pages: {
    service: { label: "Service", order: 0, access: "service:read" },
    providers: { label: "Providers", order: 1, access: "providers:read" },
    dns: { label: "DNS records", order: 2, access: "service:read" },
    domains: { label: "Domains", order: 3, access: "service:read" },
    updates: { label: "Updates", order: 4, access: "service:read" },
    flags: { label: "Flags", order: 4.5, access: "service:read" },
    database: { label: "Database", order: 4.7, access: "service:read" },
    fields: { label: "Sign-up fields", order: 4.8, access: "service:read" },
    "sign-in": { label: "Sign-in", order: 5, href: "/admin#sign-in" },
    email: { label: "Email", order: 6, access: "service:read" },
    measurements: { label: "Measurements", order: 7, href: "/admin#analytics" },
    hub: { label: "All hub settings", order: 9, href: "/admin" },
  },
} satisfies SectionMeta;
