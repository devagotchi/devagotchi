// What `settings_list` answers on a hosted hub whose configuration pins the sign-up rate, as the
// hub's catalog (`apps/hub/src/engine/config/live/catalog.rs`) words each setting: for the stories and
// tests of Settings → Service.

import type { SettingsAnswer } from "../../../../../api/generated/settings.ts";

export const settings: SettingsAnswer = {
  can_change: true,
  groups: [
    {
      id: "sign-up",
      title: "New accounts and their limits",
      help: "How fast new accounts may be made, and what an account nobody has secured yet (no password, passkey or sign-in) may hold. Only a hosted hub (tenancy multi) shows and uses these: strangers start accounts only there.",
      settings: [
        {
          key: "tenancy.starts_per_hour",
          label: "New accounts per address, per hour",
          help: "How many accounts one client address may make in an hour.",
          kind: { kind: "number", min: 1, max: 10000, unit: "accounts" },
          value: "100",
          pinned: "Set by this hub's configuration (tenancy.starts_per_hour). Change it there, or remove it there to set it here.",
        },
        {
          key: "tenancy.anonymous_connect",
          label: "Connect an AI with no sign-in",
          help: "On a hosted hub, someone with no session may connect an AI straight away, and the hub makes an account nobody has secured yet. Off: they sign in or sign up first.",
          kind: { kind: "switch" },
          value: "on",
          pinned: null,
        },
        {
          key: "tenancy.sign_up",
          label: "Who gets in",
          help: "open: a new customer is in at once. early_access: they wait until an operator lets them in (Operator, Customers). Empty: what the site says.",
          kind: { kind: "text", max: 16, placeholder: "open or early_access", empty: "Empty: the site's own setting." },
          value: "early_access",
          pinned: null,
        },
      ],
    },
    {
      id: "passwords",
      title: "Passwords",
      help: "What a password must be, for sign-up and for every change.",
      settings: [
        {
          key: "passwords.min_length",
          label: "Shortest password",
          help: "In characters. 15 to 18 is recommended; the hub never allows fewer than 8.",
          kind: { kind: "number", min: 8, max: 128, unit: "characters" },
          value: "8",
          pinned: null,
        },
      ],
    },
    {
      id: "machines",
      title: "Machine updates",
      help: "Whether machines move to the build this hub hands out by themselves. Update one any time from Machines either way.",
      settings: [
        {
          key: "machines.auto_update",
          label: "Machines update themselves",
          help: "Once an hour, and when one connects, each online machine on another build with no running jobs updates itself.",
          kind: { kind: "switch" },
          value: "on",
          pinned: null,
        },
      ],
    },
  ],
  deploy_time: [
    { key: "listen", why: "the socket the hub binds; a change needs a restart" },
    { key: "public_url", why: "the hub's own address; install.sh sets it with the domain" },
  ],
};

/** The same, as a member of staff sees it: read, not changed. */
export const staffSees: SettingsAnswer = { ...settings, can_change: false };
