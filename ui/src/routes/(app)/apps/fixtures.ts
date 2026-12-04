// The answers the connected apps screen's stories and tests show, typed against the generated
// identity types: a change to the Rust shape stops these from compiling. They are shaped as
// `engine/hub/src/identity/apps/http.rs` writes them, with the words of `identity/model.rs`
// `WORDS`, and made-up apps.

import { ApiError } from "../../../api/call.ts";
import type { AppSwitch, ConnectedApp, ConnectedApps, Scope } from "../../../api/generated/identity.ts";

const WORDS: Record<Scope, { label: string; tip: string }> = {
  "machines.run": {
    label: "Run programs on your machines",
    tip: "Run commands, scripts and builds on the machines you connected, as their account, follow them and stop them.",
  },
  "machines.files": {
    label: "Read and change files on your machines",
    tip: "Read, search, write, move and create files and folders on the machines you connected, where each machine allows.",
  },
  "machines.manage": {
    label: "Add, update and request access to machines",
    tip: "Add a machine, rename it, check that it answers, change its job limits, ask you for access to more, and use the outside services you connected.",
  },
  agenticff: {
    label: "Work on your Agentic Factory Flow boards with other AIs",
    tip: "Read and work tickets on your boards, leave notes for the other AIs and ask one for a second opinion. Without it, this app works alone.",
  },
  approvals: {
    label: "Ask you to approve risky steps",
    tip: "Ask you before it takes a step that needs your yes, and wait for your answer.",
  },
};

const switches = (off: Scope[] = []): AppSwitch[] =>
  (Object.keys(WORDS) as Scope[]).map((id) => ({ id, ...WORDS[id], on: !off.includes(id) }));

/** Claude, connected with Files left off. */
export const claude: ConnectedApp = {
  id: "fam_4f0c2a9e71b3",
  name: "Claude",
  switches: switches(["machines.files"]),
  active_at: "2026-12-02T11:40:44.530Z",
  session_ends_at: "2026-12-02T18:15:02.000Z",
};

/** A terminal signed in with `devagotchi login`: no session end but disuse. */
export const terminal: ConnectedApp = {
  id: "fam_b81d7e05c6aa",
  name: "devagotchi-cli",
  switches: switches(),
  active_at: "2026-12-01T08:03:12.411Z",
  session_ends_at: null,
};

export const apps: ConnectedApps = { apps: [claude, terminal] };

export const none: ConnectedApps = { apps: [] };

/** Files turned on for Claude: the apps now, and what the account's chain recorded. */
export const turnedOn = {
  apps: { apps: [{ ...claude, switches: switches() }, terminal] },
  recorded: "Claude: machines.run, machines.files, machines.manage, agenticff, approvals",
};

/** The browser is not signed in: `next` is the hub's sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to see the AI apps connected to your account.",
  "/auth/login?return_to=%2Fapps",
  401,
);

/** The app's session ended while the screen was open. */
export const gone = new ApiError(
  "app_not_found",
  "That app is not connected to your account any more: its session ended, or it was never yours.",
  "/apps",
  404,
);

export const unavailable = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);
