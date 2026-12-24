// What the invites' endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../../../../api/call.ts";
import type { InviteAddress, InviteMade, InviteMessage, InviteOffer, InviteRow, InvitesAnswer } from "../../../../../api/generated/tenancy.ts";

const NOW = 1_800_000_000;
const row = (extra: Partial<InviteRow>): InviteRow => ({
  id: "inv_abcdefghijklmnop",
  label: "For Grace",
  hint: "7XQ4",
  state: "live",
  uses: 0,
  uses_max: 1,
  expires_at: NOW + 7 * 86_400,
  plan: null,
  plan_name: null,
  basis: "standard",
  cohort: "",
  grant_ends_at: null,
  created_by: "Ada Lovelace",
  created_at: NOW,
  revoked_at: null,
  used_by: [],
  ...extra,
});

/** Free gives a random address only; Pro includes a friendly one (ADR 0027's `address.kinds`). */
const plans = [
  { id: "free", name: "Free", default: true, address: false },
  { id: "pro", name: "Pro", default: false, address: true },
];

/** The name spaces' addresses go on. */
const suffix = "hub.example.test";
const grace = `https://grace-hopper.${suffix}`;

/** What the engine says of the address in the form, in each state. */
const address = {
  proposed: {
    label: "grace-hopper",
    address: grace,
    state: "free",
    message: `${grace} is free: their space gets it when they accept, unless it is taken first.`,
    proposed: true,
  },
  changed: {
    label: "hopper-labs",
    address: `https://hopper-labs.${suffix}`,
    state: "free",
    message: `https://hopper-labs.${suffix} is free: their space gets it when they accept, unless it is taken first.`,
    proposed: false,
  },
  taken: { label: "grace-hopper", address: grace, state: "taken", message: `${grace} is taken: choose another.`, proposed: false },
  reserved: {
    label: "support",
    address: `https://support.${suffix}`,
    state: "reserved",
    message: '"support" is a name this hub keeps; choose another',
    proposed: false,
  },
  invalid: {
    label: "-grace",
    address: `https://-grace.${suffix}`,
    state: "invalid",
    message: "An address is 3 to 63 lowercase letters, digits and hyphens, starting and ending with a letter or digit.",
    proposed: false,
  },
} satisfies Record<string, InviteAddress>;

/** The site's note a new invite starts with. */
const note = "If you choose to accept this early access, you will receive full access during early release and testing.";

/** What an invite to Grace says, as the engine wrote it. */
const message: InviteMessage = {
  to: "grace@example.com",
  subject: "You are invited to the service",
  receives: [
    "The Pro plan ($12 a month)",
    "Every machine you run",
    "Approvals on your phone",
    "Free for early-adopters until 2027-03-31",
    `Your own address: ${grace}`,
  ],
  note,
  offers: ["50% off for your first 3 months", "20% off for life"],
  body: `You are invited to the service.\n\n${note}\n\nWhat you receive:\n- The Pro plan ($12 a month)\n- Your own address: ${grace}\n\nYour offers:\n- 50% off for your first 3 months\n- 20% off for life\n\nAccept it within 14 days with this link; it works once:\nhttps://x.test/signup#invite=9QKD-2M7X-HT4R-WB3C\n\nThe service team\n`,
};

/** 50% off for three months, then 20% off for life, as the engine labels them. */
const offers: InviteOffer[] = [
  { percent_off: 50, duration: "repeating", months: 3, label: "50% off for your first 3 months" },
  { percent_off: 20, duration: "forever", months: null, label: "20% off for life" },
];

/** Grace's invite, sent to her and opened. */
const toGrace = row({
  id: "inv_defghijklmnopqrs",
  label: "Grace",
  hint: "WB3C",
  plan: "pro",
  plan_name: "Pro",
  basis: "comped",
  cohort: "early-adopters",
  email: "grace@example.com",
  note,
  offers,
  sent_via: "email",
  sent_at: NOW,
  opened_at: NOW + 300,
  address: grace,
});

export const fixtures = {
  note,
  message,
  address,
  empty: { can_change: true, sign_up: "closed", invites: [], plans, note, mail: true, address_suffix: suffix } satisfies InvitesAnswer,
  noMail: { can_change: true, sign_up: "closed", invites: [], plans, note, mail: false, address_suffix: suffix } satisfies InvitesAnswer,
  /** A hub that gives spaces no addresses of their own: the form offers none. */
  noAddresses: { can_change: true, sign_up: "closed", invites: [], plans, note, mail: true } satisfies InvitesAnswer,
  some: {
    can_change: true,
    sign_up: "closed",
    plans,
    address_suffix: suffix,
    invites: [
      row({}),
      row({
        id: "inv_bcdefghijklmnopq",
        label: "Launch week",
        hint: "M2KD",
        uses: 3,
        uses_max: null,
        plan: "pro",
        plan_name: "Pro",
        basis: "comped",
        cohort: "early-adopters",
        used_by: [
          { username: "grace", tenant: "t-1", used_at: NOW + 60 },
          { username: "alan", tenant: "t-2", used_at: NOW + 120 },
          { username: "katherine", tenant: "t-3", used_at: NOW + 180 },
        ],
      }),
      row({ id: "inv_cdefghijklmnopqr", label: "Old", hint: "9HTR", state: "revoked", revoked_at: NOW + 10 }),
      toGrace,
      row({
        ...toGrace,
        id: "inv_efghijklmnopqrst",
        label: "Ada, myself",
        hint: "K7PQ",
        state: "used_up",
        uses: 1,
        email: "ada@example.com",
        used_by: [
          {
            username: "ada",
            tenant: "t-home",
            used_at: NOW + 900,
            made: {
              account: "acct_ada",
              space_made_at: NOW - 86_400,
              home: true,
              admitted: true,
              plan: "pro",
              plan_name: "Pro",
              basis: "comped",
              cohort: "early-adopters",
              ends_at: null,
              offers,
              addresses: [`quiet-falcon-17.${suffix}`, `ada.${suffix}`],
            },
          },
        ],
      }),
      row({
        ...toGrace,
        id: "inv_fghijklmnopqrstu",
        label: "Katherine Johnson",
        hint: "R4NT",
        state: "used_up",
        uses: 1,
        email: "katherine@example.com",
        address: `https://katherine-johnson.${suffix}`,
        used_by: [
          {
            username: "katherine",
            tenant: "t-4",
            used_at: NOW + 1200,
            made: {
              account: "acct_katherine",
              space_made_at: NOW + 1200,
              home: false,
              admitted: true,
              plan: "pro",
              plan_name: "Pro",
              basis: "comped",
              cohort: "early-adopters",
              ends_at: null,
              offers,
              addresses: [`brave-heron-42.${suffix}`, `katherine-johnson.${suffix}`],
            },
          },
        ],
      }),
    ],
    note,
    mail: true,
  } satisfies InvitesAnswer,
  /** Grace's invite, just made and emailed. */
  emailed: { invite: toGrace, code: "9QKD-2M7X-HT4R-WB3C", link: "https://x.test/signup#invite=9QKD-2M7X-HT4R-WB3C", message } satisfies InviteMade,
  /** The same, on a hub that sends no mail: its message to hand over. */
  handOver: {
    invite: { ...toGrace, sent_via: "link" },
    code: "9QKD-2M7X-HT4R-WB3C",
    link: "https://x.test/signup#invite=9QKD-2M7X-HT4R-WB3C",
    message,
  } satisfies InviteMade,
  /** The same, its email refused by the mail server. */
  emailFailed: {
    invite: { ...toGrace, sent_via: "link" },
    code: "9QKD-2M7X-HT4R-WB3C",
    link: "https://x.test/signup#invite=9QKD-2M7X-HT4R-WB3C",
    message,
    email_error: "mailbox_refused: 550 no such user",
  } satisfies InviteMade,
  madeCode: "9QKD-2M7X-HT4R-WB3C",
  invalid: new ApiError("invalid_invite", "an invite stays live 1 to 365 days", "/cloud/signups/invites", 400),
  addressTaken: new ApiError("invalid_address", `${grace} is taken: choose another.`, "/cloud/signups/invites", 400),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};

export const readOnly: InvitesAnswer = { ...fixtures.some, can_change: false };
