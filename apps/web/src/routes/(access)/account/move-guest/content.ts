// Every word the /account/move-guest screen shows (ui.md U8). What would move, the clashes and
// the receipt are the engine's (`identity_move_guest_preview`, `_confirm`); these are the words
// around them. The keys of `choices`, `kinds` and `offers` are the Rust enums' values, so the
// types check that each one has its words; `refusals` is checked against the codes the two
// endpoints declare by MoveGuestView.test.ts.

import type { ClashChoice, ClashKind, OffersMove } from "../../../../api/generated/identity.ts";

const plural = (n: number, one: string, many: string) => (n === 1 ? `1 ${one}` : `${n} ${many}`);

const kinds = {
  machine: "machine",
  board: "board",
} satisfies Record<ClashKind, string>;

export const content = {
  title: "Move your guest account into yours",
  summary: "Bring what the guest account holds into your account.",
  how: "How this works",
  help: "A guest account is the one an AI app made when it connected without signing in. Moving it brings its machines, connected AI apps and boards into your account, and closes it.",
  loading: "Reading what your guest account holds…",
  heading: (guest: string, into: string) => `Move ${guest} into ${into}`,
  moves: "What moves",
  machines: "Machines",
  apps: "Connected AI apps",
  boards: "Boards",
  reachedAs: (after: string) => `reached as ${after}`,
  counts: {
    machines: (n: number) => plural(n, "machine", "machines"),
    apps: (n: number) => plural(n, "connected AI app", "connected AI apps"),
    boards: (n: number) => plural(n, "board", "boards"),
  },
  offers: {
    none: "There is no answer to the site's offers to move.",
    moves: "Your yes to the site's offers moves with it.",
    yours_kept: "Your account's own answer to the site's offers stays; the guest's does not move.",
  } satisfies Record<OffersMove, string>,
  stays: {
    label: "What stays behind",
    title: "What stays with the closed guest account",
    close: "Close",
    lines: [
      "Its own history, settings and catalogs.",
      "Its machine access records and API keys.",
      "Its registered agents: an AI's agent binding does not follow it.",
    ],
  },
  clashes: {
    title: "Names both accounts use",
    intro: "Choose what happens to each one. Nothing moves until every one is answered, and nothing is chosen for you.",
    legend: (kind: ClashKind, name: string) => `The ${kinds[kind]} ${name}`,
    renameLabel: "New name for the guest's board",
    renameHint: "The name it has in your account after the move.",
    remaining: (n: number) =>
      n === 1 ? "1 name still needs an answer before it can move." : `${n} names still need an answer before it can move.`,
  },
  kinds,
  choices: {
    keep_yours: {
      label: "Keep yours",
      hint: (kind: ClashKind) =>
        kind === "machine"
          ? "The guest's machine does not move: it is signed out of this hub."
          : "The guest's board does not move: it stays with the closed guest account.",
    },
    rename: {
      label: "Keep the guest's under a new name",
      hint: () => "Yours keeps its name; the guest's moves in under the name you give it.",
    },
    keep_both: {
      label: "Keep both",
      hint: (_kind: ClashKind, bothAs: string) => `The guest's moves in as ${bothAs}; yours keeps its name.`,
    },
  } satisfies Record<ClashChoice, { label: string; hint: (kind: ClashKind, bothAs: string) => string }>,
  confirm: "Move it all",
  notNow: "Not now",
  failed: "It did not move",
  refusedTitle: "This account cannot move",
  retry: "Try again",
  reload: "Load it again",
  goNext: "Do that now",
  /** Each refusal the two endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub has no accounts of its own", action: "Open your account" },
    not_from_this_hub: { title: "Only this hub's own pages move an account", action: "Open your account" },
    sign_in_required: { title: "This browser is not signed in to the guest account", action: "Open your account" },
    move_expired: { title: "This move has run out of time", action: "Sign in again" },
    no_account: { title: "That sign-in reaches no account any more", action: "Secure your account" },
    same_account: { title: "There is nothing to move", action: "Open your account" },
    not_a_guest: { title: "Only a guest account moves", action: "Open your account" },
    account_disabled: { title: "That account is disabled", action: "Open your account" },
    guest_in_organisation: { title: "This guest account belongs to an organisation", action: "Open your account" },
    clash_unanswered: { title: "A name still needs an answer", action: "Choose again" },
    clash_unknown: { title: "An answer did not match a name both use", action: "Choose again" },
    choice_unavailable: { title: "That choice is not offered for this name", action: "Choose again" },
    invalid_request: { title: "The answer was not one the hub reads", action: "Choose again" },
    invalid_name: { title: "That name cannot be used", action: "Choose again" },
    name_taken: { title: "That name is already used", action: "Choose again" },
    board_workflow_kept: { title: "A board's workflow stays behind", action: "Choose again" },
    too_many_boards: { title: "Too many boards", action: "Choose again" },
    issuer_unavailable: { title: "The hub could not reach its store", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  done: {
    title: (into: string) => `Moved into ${into}`,
    body: "Your AI apps keep working, as this account, with the permissions they had. The guest account is closed, and this browser is signed in to your account.",
    moved: "Moved",
    left: "Left with the closed guest account",
    sessions: (n: number) => (n === 1 ? "1 sign-in of the guest's ended." : `${n} sign-ins of the guest's ended.`),
    records: "What each history recorded",
    columns: { tenant: "History", seq: "Entry", event: "Event", detail: "Detail" },
    account: "Open your account",
  },
  /** The hub's own pages this screen links to, and its own address (the engine's `MOVE_GUEST_PATH`). */
  paths: {
    account: "/account",
    here: "/account/move-guest",
  },
} as const;
