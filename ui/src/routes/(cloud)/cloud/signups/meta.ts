// Cloud Admin, Sign-ups: who asked to come in and waits to be let in, and the rule for who gets in
// (`tenancy_console_get`, `tenancy_admit`, `tenancy_sign_up_set`).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Sign-ups",
  order: 5,
  icon: "door",
  access: "customers:read",
  pages: { waiting: { label: "Waiting list", order: 1 } },
} satisfies SectionMeta;
