// What a customer's page's endpoints answer, as recorded and typed against the generated client
// (`apps/hub/src/commercial/tenancy/console/customer/http.rs` writes them): a customer staff added who has not
// signed in yet, an active customer with a machine and an AI app, the same customer suspended and
// as view-only staff see them; what they used; a welcome sent again; and the refusals.

import { ApiError } from "../../../../../api/call.ts";
import type { CustomerAnswer, CustomerRow, InviteRow, PlanChoice, StaffNote, TenantUsage, WelcomeSent } from "../../../../../api/generated/tenancy.ts";

const NOW = 1_800_000_000;
const DAY = 86_400;

const plans: PlanChoice[] = [
  { id: "free", name: "Free", default: true },
  { id: "pro", name: "Pro", default: false },
];

const limits = (machines: number, clients: number, most: number) => [
  { key: "projects", used: 1, most: null, unlimited: true },
  { key: "machines", used: machines, most, unlimited: false },
  { key: "clients", used: clients, most: 4, unlimited: false },
  { key: "usernames", used: 0, most: 1, unlimited: false },
  { key: "domains", used: 0, most: null, unlimited: false },
];

const graceRow: CustomerRow = {
  tenant: "t-0b6f9c2e-5d41-4a7b-9c3e-1f2a3b4c5d6e",
  waiting: false,
  since: NOW - 2 * DAY,
  plan: "pro",
  basis: "comped",
  cohort: "early-adopters",
  note: "invite inv_abcdefghijklmnop",
  ends_at: null,
  secured: true,
  sign_ins: ["email"],
  made_by: null,
  last_active: null,
  clients: 0,
  hosts: ["quiet-river-42.hub.example.org"],
  name: "Grace Hopper",
  username: null,
  email: "grace@example.com",
};

const invite: InviteRow = {
  id: "inv_abcdefghijklmnop",
  label: "Grace Hopper",
  hint: "Q7XK",
  state: "used_up",
  uses: 1,
  uses_max: 1,
  expires_at: NOW + 5 * DAY,
  plan: "pro",
  plan_name: "Pro",
  basis: "comped",
  cohort: "early-adopters",
  grant_ends_at: null,
  created_by: "Jesse",
  created_at: NOW - 2 * DAY,
  revoked_at: null,
  used_by: [],
  email: "grace@example.com",
  note: "Grace, this one is for you.",
  offers: [
    { percent_off: 50, duration: "repeating", months: 3, label: "50% off for your first 3 months" },
    { percent_off: 20, duration: "forever", months: null, label: "20% off for life" },
  ],
  sent_via: "link",
  sent_at: NOW - 2 * DAY,
  opened_at: null,
  address: null,
};

/** Grace, added by staff two days ago: her welcome link not used yet, nothing joined. */
const added: CustomerAnswer = {
  can_change: true,
  customer: graceRow,
  account: "acct_grace",
  joined_at: NOW - 2 * DAY,
  password: false,
  passkeys: 0,
  added_directly: true,
  welcome_until: NOW + 5 * DAY,
  addresses: [{ host: "quiet-river-42.hub.example.org", kind: "random" }],
  plans,
  history: [{ seq: 1, at: NOW - 2 * DAY, actor: "hub", by: null, event: "tenant.admitted", detail: "invite inv_abcdefghijklmnop" }],
  limits: limits(0, 0, 5),
  machines: [],
  apps: [],
  invite,
  notes: [],
  events: [
    { seq: 3, at: NOW - 2 * DAY, actor: "hub", by: null, event: "tenant.admitted", detail: "invite inv_abcdefghijklmnop" },
    { seq: 2, at: NOW - 2 * DAY, actor: "hub", by: null, event: "identity.linked", detail: "email" },
    { seq: 1, at: NOW - 2 * DAY, actor: "hub", by: null, event: "tenant.created", detail: "provisioned" },
  ],
  mail: false,
  welcome_days: [1, 7, 30],
  welcome_days_default: 7,
};

const samRow: CustomerRow = {
  tenant: "t-1b7d2e90-5c3a-4e1f-8b62-2f9a0c4d7e33",
  waiting: false,
  since: NOW - 40 * DAY,
  plan: "pro",
  basis: "comped",
  cohort: "friends",
  note: "Early-access pilot",
  ends_at: NOW + 60 * DAY,
  secured: true,
  sign_ins: ["google (sam@example.com)"],
  made_by: "Claude",
  last_active: NOW - 3600,
  clients: 1,
  hosts: ["sam.hub.example.org", "calm-harbor-7.hub.example.org"],
  name: "Sam Rivera",
  username: "sam",
  email: "sam@example.com",
};

const notes: StaffNote[] = [
  { id: "note_bbbbbbbbbbbbbbbb", at: NOW - 3 * DAY, author: "acct_jesse", author_name: "Jesse", text: "Asked for a second machine for their lab; agreed to Pro for the pilot.", own: true },
  { id: "note_cccccccccccccccc", at: NOW - 10 * DAY, author: "acct_avery", author_name: "Avery", text: "Prefers email over calls.", own: false },
];

/** Sam, comped on Pro for friends: two addresses, a machine, Claude connected, notes kept. */
const active: CustomerAnswer = {
  can_change: true,
  customer: samRow,
  account: "acct_sam",
  joined_at: NOW - 41 * DAY,
  password: false,
  passkeys: 0,
  added_directly: false,
  welcome_until: null,
  addresses: [
    { host: "calm-harbor-7.hub.example.org", kind: "random" },
    { host: "sam.hub.example.org", kind: "username" },
  ],
  plans,
  history: [
    { seq: 9, at: NOW - 30 * DAY, actor: "acct_jesse", by: "Jesse", event: "tenant.plan", detail: "pro, comped for friends until 2027-03-01" },
    { seq: 3, at: NOW - 40 * DAY, actor: "acct_jesse", by: "Jesse", event: "tenant.admitted", detail: "plan kept" },
    { seq: 2, at: NOW - 41 * DAY, actor: "hub", by: null, event: "tenant.waiting", detail: "early access" },
  ],
  limits: limits(1, 1, 5),
  machines: [{ name: "lab-pc", system: "linux-x86_64", online: true, last_seen: null, joined_at: NOW - 20 * DAY, build: "main-abf849f" }],
  apps: [{ name: "Claude", active_at: NOW - 3600, ends_at: NOW + 7 * DAY }],
  invite: null,
  notes,
  events: [
    { seq: 12, at: NOW - 3600, actor: "acct_sam", by: "Sam Rivera", event: "client.connected", detail: "Claude" },
    { seq: 9, at: NOW - 30 * DAY, actor: "acct_jesse", by: "Jesse", event: "tenant.plan", detail: "pro, comped for friends until 2027-03-01" },
    { seq: 3, at: NOW - 40 * DAY, actor: "acct_jesse", by: "Jesse", event: "tenant.admitted", detail: "plan kept" },
  ],
  mail: true,
  welcome_days: [1, 7, 30],
  welcome_days_default: 7,
};

/** Sam's space, suspended an hour ago for an unpaid invoice. */
const suspended: CustomerAnswer = {
  ...active,
  customer: { ...samRow, suspended_at: NOW - 3600 },
  machines: [{ ...active.machines[0]!, online: false, system: null, last_seen: NOW - 3500 }],
  events: [{ seq: 13, at: NOW - 3600, actor: "acct_jesse", by: "Jesse", event: "tenant.suspended", detail: "an unpaid invoice" }, ...active.events],
};

/** What Sam's space used over the last 30 days. */
const usage: TenantUsage = {
  tenant: samRow.tenant,
  plan: "pro",
  basis: "comped",
  cohort: "friends",
  ends: "2027-03-01",
  ended: false,
  totals: { calls: 1284, errors: 3, argument_bytes: 90_000, answer_bytes: 1_200_000, tokens: 310_000, duration_ms: 420_000 },
  top_tools: ["machine_run", "read_file", "whoami"],
  last_day: "2027-01-14",
};

const LINK = "https://app.example.com/join#dgl_9r2WxZ0pR2kLmN4sT6uW8yA1cE3gI5kM7oQ9sU1wY3b";

const sent: WelcomeSent = {
  tenant: graceRow.tenant,
  email: "grace@example.com",
  link: LINK,
  expires_at: NOW + 7 * DAY,
  mailed: false,
  message: {
    to: "grace@example.com",
    subject: "Your account is ready",
    receives: ["The Pro plan", "Free for early-adopters"],
    note: "Grace, this one is for you.",
    offers: ["50% off for your first 3 months", "20% off for life"],
    body: `Your account is ready.\n\nGrace, this one is for you.\n\nChoose your password within 7 days with this link; it works once:\n${LINK}\n\nThe team`,
  },
};

export const fixtures = {
  NOW,
  added,
  active,
  suspended,
  viewOnly: { ...active, can_change: false, customer: { ...samRow, note: undefined } } satisfies CustomerAnswer,
  usage,
  sent,
  emailed: { ...sent, mailed: true } satisfies WelcomeSent,
  /** An account an AI app made on its first connect, nobody signed in. */
  unsecured: { ...added, customer: { ...graceRow, name: null, email: null, secured: false, sign_ins: [] }, added_directly: false, welcome_until: null, invite: null } satisfies CustomerAnswer,
  notPermitted: new ApiError("not_permitted", "Your role does not include customers:manage. Nothing was changed.", "/cloud", 403),
  readRefused: new ApiError("not_permitted", "Your role does not include customers:read. Nothing was changed.", "/cloud", 403),
  unknown: new ApiError("unknown_tenant", "no customer has that space here", "/cloud/customers/customer", 404),
  ownSpace: new ApiError("own_space", "your own space is not suspended from here: another staff member does that", "/cloud/customers/customer", 409),
  notNeeded: new ApiError("welcome_not_needed", "they chose their password already: they sign in with it, or reset it from the sign-in page", "/cloud/customers/customer", 409),
  notYours: new ApiError("not_your_note", "only the person who wrote a note deletes it", "/cloud/customers/customer", 403),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
