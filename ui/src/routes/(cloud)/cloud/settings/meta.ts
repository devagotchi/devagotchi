// Cloud Admin, Settings: the providers this service runs on (its own page), then the hub's settings
// page, which the engine serves (`/admin`), at the part each link names: sign-in (Google), email,
// and all of them.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Settings",
  order: 90,
  icon: "gear",
  pages: {
    providers: { label: "Providers", order: 0 },
    "sign-in": { label: "Sign-in", order: 1, href: "/admin#sign-in" },
    email: { label: "Email", order: 2, href: "/admin#mail" },
    measurements: { label: "Measurements", order: 3, href: "/admin#visits" },
    hub: { label: "All hub settings", order: 9, href: "/admin" },
  },
} satisfies SectionMeta;
