// The answers the /account/move-guest screen's stories and tests show, typed against the
// generated identity types: a change to the Rust shape stops these from compiling. They are
// shaped as `identity/accounts/merge/service.rs` writes them (its message, its `both_as`
// names), with made-up accounts, machines and boards.

import { ApiError } from "../../../../api/call.ts";
import type { MoveGuestPreview, MoveGuestReceipt } from "../../../../api/generated/identity.ts";

/** A guest with a machine, an app and a board, none of whose names the account uses. */
export const preview: MoveGuestPreview = {
  guest: "New account",
  into: "Sam",
  counts: { machines: 1, apps: 1, boards: 1, offers: 1 },
  machines: [{ name: "office-pc", after: "t3f9a2-office-pc" }],
  apps: ["Claude"],
  boards: [{ name: "site", after: "site" }],
  offers: "moves",
  clashes: [],
  message:
    "Move what your guest account holds into Sam: 1 machine, 1 connected AI app and 1 board, with your yes to the offers. Your AI apps keep working, as Sam, with the permissions and the session end they have now; the guest account then closes.",
};

/** The same guest, with a machine and a board whose names the account uses too. */
export const clashing: MoveGuestPreview = {
  guest: "New account",
  into: "Sam",
  counts: { machines: 2, apps: 1, boards: 2, offers: 0 },
  machines: [
    { name: "office-pc", after: "t3f9a2-office-pc" },
    { name: "web-1", after: "t3f9a2-web-1" },
  ],
  apps: ["Claude"],
  boards: [
    { name: "site", after: "site" },
    { name: "notes", after: "notes-2" },
  ],
  offers: "yours_kept",
  clashes: [
    { kind: "machine", name: "web-1", choices: ["keep_yours", "keep_both"], both_as: "t3f9a2-web-1" },
    { kind: "board", name: "notes", choices: ["keep_yours", "rename", "keep_both"], both_as: "notes-2" },
  ],
  message:
    "Move what your guest account holds into Sam: 2 machines, 1 connected AI app and 2 boards. Your AI apps keep working, as Sam, with the permissions and the session end they have now; the guest account then closes. 2 of its names are already used in Sam: choose for each before it moves.",
};

/** The receipt of the clashing move, its machine kept as the account's and its board renamed. */
export const receipt: MoveGuestReceipt = {
  into: "Sam",
  moved: { machines: 1, apps: 1, boards: 2, offers: 0 },
  left: { machines: 1, apps: 0, boards: 0, offers: 0 },
  sessions_ended: 1,
  records: [
    {
      tenant: "t3f9a2",
      seq: 4,
      event: "account.merged",
      detail: '{"into":"acct-sam"}',
      hash: "5d0c1e9a7b3f42c8a1e6d4b2f09c7a35e81b6d2f4c9a0e73b5d18f2a6c4e9b07",
    },
    {
      tenant: "t-sam",
      seq: 12,
      event: "account.merged",
      detail: '{"from":"acct-guest"}',
      hash: "a17e3c5b9d2f4086c1b7e9a3d5f20c48b6e1a9d37f5c2b0e84a6d1f9c3b7e520",
    },
  ],
};

/** The browser's move cookie ran out: its sign-in is to be proved again. */
export const expired = new ApiError(
  "move_expired",
  "Sign in with your own account again, from this guest account's page, to move it.",
  "/account#secure",
  409,
);

/** A rename the account already uses, refused by the confirm: the person chooses again here. */
export const nameTaken = new ApiError("name_taken", "Sam already has a board called site.", "/account/move-guest", 409);

/** The hub's store did not answer: `next` is words, not a page. */
export const unavailable = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);
