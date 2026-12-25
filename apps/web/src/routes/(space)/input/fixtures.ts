// The answers the request page's stories and tests show, typed against the generated input
// types: a change to the Rust shape stops these from compiling. They are shaped as
// `apps/hub/src/agenticff/input/http.rs` writes them, for `connection_add` (a Resend key) and for a
// request with a question an AI must not guess. No secret is in any of them: the hub never
// answers with one.

import { ApiError } from "../../../api/call.ts";
import type { InputAnswered, InputRequest } from "../../../api/generated/input.ts";

/** Claude asks for the person's Resend key, to connect Resend. */
export const resendKey: InputRequest = {
  id: "in_5f0c1d2e3a4b5c6d7e8f9a0b1c2d3e4f",
  action: "connection_add",
  summary: "Connect Resend (email) as resend",
  asked_by: "Claude",
  questions: [
    {
      field: "key",
      class: "secret",
      question: "Your Resend (email) key",
      choices: [],
      hint: "re_…",
      link: "https://resend.com/api-keys",
      kept: false,
    },
  ],
  expires_at: "2026-12-05T11:00:00.000Z",
};

/** The same, for a connection that holds a key already: left empty, it stays. */
export const keyKept: InputRequest = {
  ...resendKey,
  id: "in_0a1b2c3d4e5f60718293a4b5c6d7e8f9",
  questions: resendKey.questions.map((question) => ({ ...question, kept: true })),
};

/** An app the hub knows no name for asks a choice and a secret. */
export const choiceAndSecret: InputRequest = {
  id: "in_9e8d7c6b5a4f3e2d1c0b9a8f7e6d5c4b",
  action: "connection_add",
  summary: "Connect GitHub as github-ci",
  asked_by: null,
  questions: [
    {
      field: "region",
      class: "ask",
      question: "Which region?",
      choices: ["eu", "us"],
      hint: "",
      link: null,
      kept: false,
    },
    {
      field: "key",
      class: "secret",
      question: "Your GitHub key",
      choices: [],
      hint: "github_pat_… (fine-grained)",
      link: "https://github.com/settings/personal-access-tokens",
      kept: false,
    },
  ],
  expires_at: "2026-12-05T11:30:00.000Z",
};

/** The key typed, checked and kept: what the account recorded, the key only as set. */
export const done: InputAnswered = {
  id: resendKey.id,
  recorded: "resend: resend",
  secrets: [{ field: "key", set: true, label: "Resend (email) key", set_at: "2026-12-05T10:12:00.000Z" }],
};

/** The browser is not signed in: `next` is the hub's sign-in, back to this request. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to answer your AI's request.",
  "/auth/login?return_to=%2Finput%3Frequest%3Din_5f0c1d2e3a4b5c6d7e8f9a0b1c2d3e4f",
  401,
);

/** The link was made for another account: nothing to type here. */
export const notYours = new ApiError(
  "input_not_yours",
  "No request with this id was made for this account.",
  "Type nothing on this page. If your AI gave you this link, sign in as the account it uses and open the link again.",
  403,
);

export const expired = new ApiError(
  "input_expired",
  "This request ended without an answer; a new one is needed.",
  "Ask your AI to ask again: it gets a new link.",
  410,
);

/** The service refused the key the person typed: its words, never the key. */
export const keyRefused = new ApiError(
  "key_refused",
  "Resend (email) refused this key (401). Make a new one at https://resend.com/api-keys.",
  "Check the key and send it again; nothing was kept.",
  400,
);

export const unavailable = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);
