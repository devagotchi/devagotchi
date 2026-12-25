-- Staff roles (operator, 2026-12-10): one account, and the roles it holds. An operator runs the
-- hosted service (the operator page and the hub's settings); staff see the operator page. A
-- role holder keeps the space every account has, so they see the service as a customer too.
-- A role is taken by spending a one-time role link while signed in: the hub's first operator's
-- from the server (`devagotchi hub role-link`), later ones from the operator page. Hub-wide
-- rows, as auth_sign_in_settings: no tenant, no row security.
CREATE TABLE devagotchi.auth_roles (
  account_id TEXT NOT NULL REFERENCES devagotchi.auth_accounts(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('operator', 'staff')),
  granted_by TEXT NOT NULL,
  granted_at BIGINT NOT NULL,
  PRIMARY KEY (account_id, role)
);

-- A role link: only its SHA-256 is kept; it is spent once, by the account that opens it.
CREATE TABLE devagotchi.auth_role_links (
  hash TEXT PRIMARY KEY,
  role TEXT NOT NULL CHECK (role IN ('operator', 'staff')),
  issued_by TEXT NOT NULL,
  issued_at BIGINT NOT NULL,
  expires_at BIGINT NOT NULL,
  spent_by TEXT,
  spent_at BIGINT
);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_roles TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_role_links TO devagotchi_hub;
  END IF;
END $$;
