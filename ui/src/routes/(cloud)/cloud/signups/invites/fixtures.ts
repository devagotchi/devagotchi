// What the invites' endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../../../../api/call.ts";
import type { InviteRow, InvitesAnswer } from "../../../../../api/generated/tenancy.ts";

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

const plans = [
  { id: "free", name: "Free", default: true },
  { id: "pro", name: "Pro", default: false },
];

export const fixtures = {
  empty: { can_change: true, sign_up: "closed", invites: [], plans } satisfies InvitesAnswer,
  some: {
    can_change: true,
    sign_up: "closed",
    plans,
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
    ],
  } satisfies InvitesAnswer,
  madeCode: "9QKD-2M7X-HT4R-WB3C",
  invalid: new ApiError("invalid_invite", "an invite stays live 1 to 365 days", "/cloud/signups/invites", 400),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};

export const readOnly: InvitesAnswer = { ...fixtures.some, can_change: false };
