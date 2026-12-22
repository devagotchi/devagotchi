// Cloud Admin, Overview: the service at a glance (`tenancy_service_get`, `tenancy_usage_get`), and
// the steps that get it ready (the setup guide, with `dns_get` for the domain).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Overview",
  order: 0,
  icon: "gauge",
  access: "service:read",
  pages: {
    service: { label: "Summary", order: 1 },
    setup: { label: "Setup", order: 2 },
  },
} satisfies SectionMeta;
