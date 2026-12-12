-- Central sign-in (C14, .ai/dev/plans/cloud-edition.md, decision 4). People sign in on the hub's
-- own address; a tenant's other address (C12) hands sign-in off to it and back.

-- The host a session was opened for: NULL is the hub's own address, any other is a tenant's
-- host the session was handed off to. A session counts only where it was opened.
ALTER TABLE devagotchi.auth_sessions ADD COLUMN host TEXT;

-- A hand-off: a one-time code the hub's own address gives a signed-in person for one host their
-- tenant holds, which that host spends once, within a minute, for a session of its own. Only
-- the code's SHA-256 is kept.
CREATE TABLE devagotchi.auth_handoffs (
  hash TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants(id),
  account TEXT NOT NULL,
  host TEXT NOT NULL CHECK (host = lower(host)),
  return_to TEXT NOT NULL CHECK (left(return_to, 1) = '/'),
  created_at BIGINT NOT NULL,
  expires_at BIGINT NOT NULL,
  FOREIGN KEY (tenant_id, account) REFERENCES devagotchi.auth_accounts(tenant_id, id)
);
CREATE INDEX auth_handoffs_expiry ON devagotchi.auth_handoffs (tenant_id, expires_at);
ALTER TABLE devagotchi.auth_handoffs ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.auth_handoffs FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.auth_handoffs
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

-- The tenant a hand-off belongs to, and nothing else: how the host spending it finds the row.
CREATE FUNCTION devagotchi.handoff_tenant(code_hash text)
RETURNS text LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT tenant_id FROM auth_handoffs WHERE hash = code_hash
$$;
REVOKE ALL ON FUNCTION devagotchi.handoff_tenant(text) FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_handoffs TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.handoff_tenant(text) TO devagotchi_hub;
  END IF;
END $$;
