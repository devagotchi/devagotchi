// The answers the connections screen's stories and tests show, typed against the generated
// connections types: a change to the Rust shape stops these from compiling. They are shaped as
// `engine/hub/src/connections/http.rs` writes them, with a few of the catalog's services
// (`connections/catalog/model.rs`) and made-up connections. No key is in any of them: the hub
// never answers with one.

import { ApiError } from "../../../api/call.ts";
import type { ConnectionRow, ConnectionsAnswer, ServiceOffer } from "../../../api/generated/connections.ts";

const services: ServiceOffer[] = [
  { id: "resend", title: "Resend (email)", keys_at: "https://resend.com/api-keys", key_hint: "re_…" },
  { id: "stripe", title: "Stripe (payments)", keys_at: "https://dashboard.stripe.com/apikeys", key_hint: "sk_test_… or rk_… (a restricted key)" },
  { id: "github", title: "GitHub", keys_at: "https://github.com/settings/personal-access-tokens", key_hint: "github_pat_… (fine-grained)" },
  { id: "anthropic", title: "Anthropic", keys_at: "https://console.anthropic.com/settings/keys", key_hint: "sk-ant-…" },
];

const where = {
  call_url: "https://hub.example.org/api/v1/connections/call",
  keys_url: "https://hub.example.org/app/keys",
};

/** Resend, called by an app this morning. */
export const resend: ConnectionRow = {
  name: "resend",
  service: "resend",
  title: "Resend (email)",
  hint: "…3456",
  reference: null,
  created_at: "2026-12-01T09:12:00.000Z",
  last_used_at: "2026-12-03T08:40:11.000Z",
};

/** A second GitHub key, never called yet. */
export const github: ConnectionRow = {
  name: "github-ci",
  service: "github",
  title: "GitHub",
  hint: "…k9Qz",
  reference: null,
  created_at: "2026-12-02T17:03:45.000Z",
  last_used_at: null,
};

export const list: ConnectionsAnswer = { connections: [resend, github], services, vaultix: false, ...where };

export const none: ConnectionsAnswer = { connections: [], services, vaultix: false, ...where };

/** Stripe's key kept in the person's Vaultix: the hub holds only where it is. */
export const fromVaultix: ConnectionRow = {
  name: "stripe",
  service: "stripe",
  title: "Stripe (payments)",
  hint: "",
  reference: "vaultix://p1/prod/apps#STRIPE_KEY",
  created_at: "2026-12-03T10:30:00.000Z",
  last_used_at: null,
};

/** A hub that reads from the person's Vaultix, with one connection from it. */
export const withVaultix: ConnectionsAnswer = { connections: [resend, fromVaultix], services, vaultix: true, ...where };

/** Stripe just connected: the list now, and what the account's chain recorded. */
export const added = {
  list: {
    ...list,
    connections: [
      resend,
      {
        name: "stripe",
        service: "stripe",
        title: "Stripe (payments)",
        hint: "…7Lw2",
        reference: null,
        created_at: "2026-12-03T10:00:00.000Z",
        last_used_at: null,
      },
      github,
    ],
  } satisfies ConnectionsAnswer,
  recorded: "stripe: stripe",
};

/** The browser is not signed in: `next` is the hub's sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to see and change your connections.",
  "/auth/login?return_to=%2Fconnections",
  401,
);

/** The service refused the key the person pasted: its words, never the key. */
export const keyRefused = new ApiError(
  "key_refused",
  "Resend (email) refused this key (401). Make a new one at https://resend.com/api-keys.",
  "/connections",
  400,
);

/** Vaultix stopped taking the hub's machine identity: its owner fixes it on /admin. */
export const vaultixSignIn = new ApiError(
  "vaultix_sign_in",
  "Vaultix refused the hub's machine identity (HTTP 401): check its client id and client secret on /admin#vaultix.",
  "/admin#vaultix",
  502,
);

export const unavailable = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);
