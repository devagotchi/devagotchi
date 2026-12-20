// Cloud Admin, Overview: the service at a glance (`tenancy_service_get`, `tenancy_usage_get`).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Overview",
  order: 0,
  icon: "gauge",
  access: "service:read",
  pages: { service: { label: "The service", order: 1 } },
} satisfies SectionMeta;
