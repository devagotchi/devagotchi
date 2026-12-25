// The answers the approval screen's stories and tests show, typed against the generated
// `ConsentAnswer`: a change to the Rust shape stops these from compiling. They are shaped as
// `apps/hub/src/identity/consent/model.rs` `answer` writes them, with the words of
// `identity/model.rs` `WORDS` and `NEVER`.

import { ApiError } from "../../../../api/call.ts";
import type { ConsentAnswer } from "../../../../api/generated/identity.ts";

/** Claude asks for everything, for a person who is signed in. */
export const answer: ConsentAnswer = {
  app: "Claude",
  origin: "https://claude.ai",
  account: "Sam",
  scopes: [
    {
      id: "machines.run",
      label: "Run programs on your machines",
      tip: "Run commands, scripts and builds on the machines you connected, as their account, follow them and stop them.",
      on: true,
      field: "allow.machines.run",
    },
    {
      id: "machines.files",
      label: "Read and change files on your machines",
      tip: "Read, search, write, move and create files and folders on the machines you connected, where each machine allows.",
      on: true,
      field: "allow.machines.files",
    },
    {
      id: "machines.manage",
      label: "Add, update and request access to machines",
      tip: "Add a machine, rename it, check that it answers, change its job limits, ask you for access to more, and use the outside services you connected.",
      on: true,
      field: "allow.machines.manage",
    },
    {
      id: "agenticff",
      label: "Work on your Agentic Factory Flow boards with other AIs",
      tip: "Read and work tickets on your boards, leave notes for the other AIs and ask one for a second opinion. Without it, this app works alone.",
      on: true,
      field: "allow.agenticff",
    },
    {
      id: "approvals",
      label: "Ask you to approve risky steps",
      tip: "Ask you before it takes a step that needs your yes, and wait for your answer.",
      on: true,
      field: "allow.approvals",
    },
  ],
  never: [
    "It never sees your password or how you sign in.",
    "It never reaches another person's machines.",
    "It never gets past an approval you have not given.",
  ],
  session_hours: { offered: [1, 8, 24], default: 8, field: "session_hours" },
  form: {
    action: "/oauth/authorize",
    hidden: [
      { name: "client_id", value: "dgc_4f0c2a9e71b3" },
      { name: "redirect_uri", value: "https://claude.ai/api/mcp/auth_callback" },
      { name: "code_challenge", value: "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM" },
      { name: "resource", value: "https://hub.test/mcp" },
      { name: "scope", value: "machines.run machines.files machines.manage agenticff approvals offline_access" },
      { name: "state", value: "s1" },
      { name: "switches", value: "1" },
    ],
    decision: "decision",
    approve: "approve",
    deny: "deny",
  },
  sign_in: "/auth/login?return_to=%2Foauth%2Fauthorize%3Fclient_id%3Ddgc_4f0c2a9e71b3",
};

/** Cursor names only two scopes, for someone with no account yet: Connect makes theirs. */
export const newAccount: ConsentAnswer = {
  ...answer,
  app: "Cursor",
  origin: "http://127.0.0.1:33418",
  account: null,
  scopes: answer.scopes.filter((scope) => scope.id === "machines.files" || scope.id === "approvals"),
};

/** The browser is not signed in where Connect makes no account: `next` is the sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to connect this app to your account.",
  "/auth/login?return_to=%2Foauth%2Fauthorize%3Fclient_id%3Ddgc_4f0c2a9e71b3",
  401,
);

/** The app is not registered here: `next` is words, since the hub cannot send it back. */
export const unknownApp = new ApiError(
  "client_unknown",
  "The app asking is not registered with this hub. Add the hub to it again.",
  "Add this hub to the app again, then connect from the app.",
  400,
);

/** A request the app may hear about: `next` is its own address, carrying the error. */
export const toApp = new ApiError(
  "invalid_request",
  "PKCE with code_challenge_method S256 is required",
  "https://claude.ai/api/mcp/auth_callback?error=invalid_request&error_description=PKCE%20with%20code_challenge_method%20S256%20is%20required&state=s1&iss=https%3A%2F%2Fhub.test",
  400,
);

/** The hub could not check the sign-in. */
export const unavailable = new ApiError(
  "issuer_unavailable",
  "The hub could not reach its store.",
  "Try again in a moment.",
  503,
);
