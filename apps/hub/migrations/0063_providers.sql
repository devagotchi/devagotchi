-- The providers this service runs on (platform-foundations D3): each connected account at a
-- provider of the catalog (`engine/providers`), its settings that are not secret, and each secret
-- sealed under `provider:<id>:<credential>` (identity/sealed.rs) with only a hint beside it. One
-- per kind is in use. Every connect, check, use and disconnect is on the audit chain. The hub's
-- own, not a tenant's: no tenant column, and staff reach it through the operator's console.
CREATE TABLE devagotchi.providers_accounts (
  id TEXT PRIMARY KEY CHECK (id ~ '^prv-[0-9a-f]{32}$'),
  kind TEXT NOT NULL CHECK (kind IN ('dns', 'email', 'sms', 'sign-in', 'payments', 'telemetry')),
  provider TEXT NOT NULL CHECK (provider ~ '^[a-z0-9-]{1,64}$'),
  label TEXT NOT NULL CHECK (length(label) BETWEEN 1 AND 80),
  -- The credentials that are not secret: an account id, a region, a sender number.
  settings JSONB NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(settings) = 'object'),
  -- Each secret credential: {"<credential>": {"sealed": "...", "hint": "…4f2a"}}.
  secrets JSONB NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(secrets) = 'object'),
  in_use BOOLEAN NOT NULL DEFAULT false,
  checked_at BIGINT,
  check_ok BOOLEAN,
  check_message TEXT CHECK (check_message IS NULL OR length(check_message) <= 400),
  created_by TEXT NOT NULL,
  created_at BIGINT NOT NULL,
  updated_at BIGINT NOT NULL,
  CONSTRAINT providers_accounts_label UNIQUE (kind, label)
);
CREATE UNIQUE INDEX providers_accounts_in_use ON devagotchi.providers_accounts (kind) WHERE in_use;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.providers_accounts TO devagotchi_hub;
  END IF;
END $$;
