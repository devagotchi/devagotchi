// Cloud Admin, Installation: the installs of the product its operator ships, as their daily
// anonymous reports tell this hub (ops_installs_get; POA&M 62). Installs: how many, on which
// build, channel and platform, active over the last day, week and month, and each install.
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Installation",
  order: 45,
  icon: "server",
  access: "service:read",
  pages: { installs: { label: "Installs", order: 1 } },
} satisfies SectionMeta;
