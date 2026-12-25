// The answers Settings › Database's stories and tests show, typed against the generated database
// types: a change to the Rust shape stops these from compiling. `healthy` is the answer
// `database_get` gave on the test hub (PostgreSQL 18.7 with pgvector 1.0.0, 2026-12-24), its
// connections from a server with others at work; each other state changes what that state
// changes. The vault's names are the ones each domain seals under (database/service.rs).

import { ApiError } from "../../../../../api/call.ts";
import type { DatabaseAnswer, VaultAnswer } from "../../../../../api/generated/database.ts";

export const healthy: DatabaseAnswer = {
  server: {
    version: "18.7 (Debian 18.7-1.pgdg12+5)",
    major: 18,
    place: "local socket/devagotchi",
    size_bytes: 14_431_935,
    started_at: 1_798_141_319,
  },
  connections: { in_use: 7, here: 5, limit: 50, reserved: 3 },
  health: { answered_ms: 3, read_only: false, tenant_rls: true },
  extensions: [
    { name: "plpgsql", version: "1.0", schema: "pg_catalog" },
    { name: "vector", version: "1.0.0", schema: "public" },
  ],
  wanted: [{ name: "vector", version: "1.0.0", missing: null, message: null, needed_by: ["search_by_meaning"] }],
  histories: [
    { kind: "hub", table: "_sqlx_migrations", applied: 72, newest: 78, description: "vector extension", known: 78 },
    { kind: "boards", table: "_agenthub_migrations", applied: 9, newest: 9, description: "event request correlation", known: 9 },
    { kind: "store", table: "_store_migrations", applied: 1, newest: 1, description: "request receipts", known: 1 },
  ],
};

const without = (missing: string, message: string | null = null): DatabaseAnswer => ({
  ...healthy,
  extensions: healthy.extensions.filter((extension) => extension.name !== "vector"),
  wanted: [{ name: "vector", version: null, missing, message, needed_by: ["search_by_meaning"] }],
});

/** On the stock image, before the move: the server has no pgvector. */
export const noVector = without("not_offered");

/** A managed Postgres whose role may not add it, in the server's words. */
export const notPermitted = without("not_permitted", 'permission denied to create extension "vector"');

/** The server gained it after the hub started. */
export const nextStart = without("next_start");

/** Close to the server's limit, on a standby that only reads, with a newer build's changes. */
export const strained: DatabaseAnswer = {
  ...healthy,
  connections: { in_use: 44, here: 40, limit: 50, reserved: 3 },
  health: { answered_ms: 412, read_only: true, tenant_rls: true },
  histories: [{ ...healthy.histories[0]!, applied: 74, newest: 80, description: "database backups" }, ...healthy.histories.slice(1)],
};

export const kept: VaultAnswer = {
  secrets: [
    {
      name: "connection:t-5f0c2e7a9b1d4c38:resend",
      domain: "connections",
      what: "connection_key",
      of: "resend",
      table: "connector_keys",
      sealed_at: 1_798_100_000,
      hint: "4f2a",
    },
    { name: "vaultix.client_secret", domain: "connections", what: "vaultix_secret", of: "https://vaultix.example.com", table: "hub_settings", sealed_at: null, hint: null },
    { name: "google", domain: "identity", what: "sign_in_secret", of: "google", table: "auth_sign_in_settings", sealed_at: 1_798_000_000, hint: null },
    { name: "signals.ops.token", domain: "notify", what: "signal_token", of: "ops", table: "signal_sinks", sealed_at: null, hint: null },
    { name: "clickhouse", domain: "ops", what: "clickhouse_password", of: "https://clickhouse.example.com:8443", table: "analytics_settings", sealed_at: 1_797_900_000, hint: null },
    {
      name: "provider:prv-3a9e1c0d7b2f4e6a8c5d1b0e9f7a2c4d:server_token",
      domain: "providers",
      what: "provider_credential",
      of: "Postmark (server_token)",
      table: "providers_accounts",
      sealed_at: 1_798_050_000,
      hint: "…9a1c",
    },
  ],
};

export const emptyVault: VaultAnswer = { secrets: [] };

export const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud", 403);
export const unavailable = new ApiError("issuer_unavailable", "The hub could not read its database just now. Try again in a minute.", "/cloud/settings/database", 503);
