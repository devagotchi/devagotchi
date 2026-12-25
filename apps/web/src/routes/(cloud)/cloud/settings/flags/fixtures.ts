// What `flags_list` answers on the hosted service's own build (`main`), as the engine declares its
// flags (apps/hub/src/ops/flags): typed by the generated client, so a change to the Rust shape stops
// these from compiling. For the stories and tests of Settings › Flags.
import type { Evaluation, FlagsAnswer, FlagView } from "../../../../../api/generated/flags.ts";

const evaluation = (key: string, value: boolean | string, reason: Evaluation["reason"]): Evaluation => ({
  key,
  value,
  variant: typeof value === "boolean" ? (value ? "on" : "off") : value,
  reason,
  error_code: null,
});

/** What every release flag ships with: on in development and CI builds and on a self-hosted hub. */
const releaseRules: FlagView["declared"] = [
  { when: [{ channel: "dev" }], value: true },
  { when: [{ channel: "ci" }], value: true },
  { when: [{ edition: "self_hosted" }], value: true },
];

const release = (key: string, label: string, owner: string, days: number, date = "2027-01-31"): FlagView => ({
  key,
  label,
  owner,
  kind: "release",
  remove_by: date,
  last_day: { date, days_left: days, due: days < 0 ? "past" : days <= 14 ? "soon" : "ahead" },
  type: "boolean",
  values: [],
  default: false,
  declared: releaseRules,
  shipped: [
    { edition: "self_hosted", value: true },
    { edition: "hosted", value: false },
  ],
  rules: [],
  changed_by: null,
  changed_at: null,
  ui: true,
  evaluation: evaluation(key, false, "DEFAULT"),
  signed_out: evaluation(key, false, "DEFAULT"),
  home: null,
});

const push: FlagView = {
  ...release("notify.push", "Phone notifications: turning them on for a device, and a test approval.", "notify", 39),
  rules: [
    { when: [{ role: "support" }], value: true },
    { when: [{ plan: "pro" }, { host: "custom" }], value: true },
  ],
  changed_by: "Jesse",
  changed_at: "2026-12-22T16:40:00Z",
  evaluation: evaluation("notify.push", true, "TARGETING_MATCH"),
};

const signUp: FlagView = {
  key: "tenancy.sign_up",
  label: "Who may sign up: nobody, only with an invite, anyone onto the waiting list, or anyone at once.",
  owner: "tenancy",
  kind: "ops",
  remove_by: null,
  last_day: null,
  type: "string",
  values: ["nobody", "invite_only", "waiting_list", "open"],
  default: "invite_only",
  declared: [
    { when: [{ edition: "self_hosted" }], value: "nobody" },
    { when: [{ channel: "dev" }], value: "open" },
    { when: [{ channel: "ci" }], value: "open" },
  ],
  shipped: [
    { edition: "self_hosted", value: "nobody" },
    { edition: "hosted", value: "invite_only" },
  ],
  rules: [{ when: [], value: "waiting_list" }],
  changed_by: "Jesse",
  changed_at: "2026-12-21T09:12:00Z",
  ui: true,
  evaluation: evaluation("tenancy.sign_up", "waiting_list", "STATIC"),
  signed_out: evaluation("tenancy.sign_up", "waiting_list", "STATIC"),
  home: "/cloud/signups/waiting#sign-up",
};

export const flags: FlagsAnswer = {
  flags: [
    release("dns.untried_adapters", "Reading and setting DNS records at a provider the hub has not yet been run against (every DNS provider but Cloudflare).", "dns", 39),
    push,
    release("tenancy.own_domains", "A space's own domain: adding one, checking its records, setting them through the space's DNS connection.", "tenancy", 39),
    signUp,
  ],
  changes: [
    { key: "notify.push", at: "2026-12-22T16:40:00Z", by: "Jesse", you: true, rules: push.rules },
    { key: "notify.push", at: "2026-12-22T15:02:00Z", by: "Jesse", you: true, rules: null },
    { key: "tenancy.sign_up", at: "2026-12-21T09:12:00Z", by: "Jesse", you: true, rules: signUp.rules },
    { key: "tenancy.sign_up", at: "2026-12-20T18:00:00Z", by: "install", you: false, rules: [{ when: [], value: "invite_only" }] },
  ],
  today: "2026-12-23",
  channel: "main",
  can_change: true,
};

/** The same, read by someone whose role reads the service and does not change its settings. */
export const readOnly: FlagsAnswer = {
  ...flags,
  changes: flags.changes.map((change) => ({ ...change, you: false })),
  can_change: false,
};

/** Release flags near and past their last day. */
export const nearTheirDay: FlagsAnswer = {
  ...flags,
  flags: [
    release("dns.untried_adapters", "Reading and setting DNS records at a provider the hub has not yet been run against (every DNS provider but Cloudflare).", "dns", -2, "2026-12-21"),
    push,
    release("tenancy.own_domains", "A space's own domain: adding one, checking its records, setting them through the space's DNS connection.", "tenancy", 9, "2027-01-01"),
    signUp,
  ],
};

/** A hub where nobody has changed a flag yet. */
export const untouched: FlagsAnswer = {
  ...flags,
  flags: flags.flags.map((flag) => ({ ...flag, rules: [], changed_by: null, changed_at: null })),
  changes: [],
};
