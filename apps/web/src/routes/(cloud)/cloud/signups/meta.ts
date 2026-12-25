// Cloud Admin, Sign-ups: who asked to come in and waits to be let in, the rule for who gets in
// (`tenancy_console_get`, `tenancy_admit`, `tenancy_sign_up_set`), and the invite codes that let
// someone in whatever the rule (`tenancy_invites_list`, `tenancy_invite_make`,
// `tenancy_invite_preview`, `tenancy_invite_revoke`), with the friendly address their space gets
// (`tenancy_invite_address`, POA&M 322).
import type { SectionMeta } from "../../section.ts";

export const meta = {
  label: "Sign-ups",
  order: 5,
  icon: "door",
  access: "customers:read",
  pages: {
    waiting: { label: "Waiting list", order: 1 },
    invites: { label: "Invites", order: 2 },
  },
} satisfies SectionMeta;
