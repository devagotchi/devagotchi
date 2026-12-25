-- A tenant's own domain (cloud-edition C15, POA&M 97, .ai/areas/product/cloud-edition.md): a
-- domain the tenant adds on its address page, the records that prove it is theirs and point it at
-- the service, and what the last check found. It becomes the tenant's `custom` host in
-- `tenancy_hosts` only once both records check out (`tenancy::address`). A domain is only ever
-- one tenant's host; while it waits, each tenant that adds it has a claim of its own, with a
-- token of its own, so nobody blocks a domain by adding it first.
CREATE TABLE devagotchi.tenancy_domains (
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants(id),
  host TEXT NOT NULL CHECK (host = lower(host) AND length(host) BETWEEN 4 AND 253),
  -- What the TXT record at `_hub-verify.<host>` holds: published, so not a secret.
  token TEXT NOT NULL CHECK (token ~ '^[0-9a-f]{32}$'),
  -- The tenant's live domain this one takes the place of once it checks out.
  replaces TEXT,
  -- Each record's state at the last check, and what DNS answered: [{purpose, state, found}].
  checked JSONB NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(checked) = 'array'),
  checked_at BIGINT,
  message TEXT CHECK (message IS NULL OR length(message) <= 600),
  created_by TEXT NOT NULL,
  created_at BIGINT NOT NULL,
  PRIMARY KEY (tenant_id, host)
);
ALTER TABLE devagotchi.tenancy_domains ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.tenancy_domains FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.tenancy_domains
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

-- Signing in on a tenant's own domain: the hub's sign-in host hands the browser back with a
-- one-time code, bound to the tenant, the domain and the browser that asked (`state`, a hash of
-- the cookie it set). Only the code's SHA-256 is kept; it works once and for a minute.
CREATE TABLE devagotchi.tenancy_handoffs (
  hash TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants(id),
  host TEXT NOT NULL,
  account TEXT NOT NULL,
  state TEXT NOT NULL,
  expires_at BIGINT NOT NULL
);
CREATE INDEX tenancy_handoffs_expiry ON devagotchi.tenancy_handoffs (tenant_id, expires_at);
ALTER TABLE devagotchi.tenancy_handoffs ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.tenancy_handoffs FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.tenancy_handoffs
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

-- The address a session was opened for: a tenant's own domain, by a hand-off; NULL, the hub's own
-- addresses. A session is good only at the address it was opened for.
ALTER TABLE devagotchi.auth_sessions ADD COLUMN host TEXT
  CHECK (host IS NULL OR (host = lower(host) AND length(host) BETWEEN 4 AND 253));

-- Every tenant's own domain, and nothing else: what the edge may get a certificate for, which the
-- hub keeps in memory so that a name nobody holds costs the database nothing.
CREATE FUNCTION devagotchi.custom_hosts()
RETURNS SETOF text LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT host FROM tenancy_hosts WHERE kind = 'custom'
$$;
REVOKE ALL ON FUNCTION devagotchi.custom_hosts() FROM PUBLIC;

-- A domain that moves to the tenant `claimant` proved it with its own record: the host leaves the
-- tenant that held it, and that tenant's id is returned (NULL when nobody else held it).
CREATE FUNCTION devagotchi.release_custom_host(name text, claimant text)
RETURNS text LANGUAGE sql VOLATILE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  WITH gone AS (
    DELETE FROM tenancy_hosts
    WHERE host = release_custom_host.name AND kind = 'custom'
      AND tenant_id <> release_custom_host.claimant
    RETURNING tenant_id
  ), forgotten AS (
    DELETE FROM tenancy_domains
    WHERE host = release_custom_host.name AND tenant_id IN (SELECT tenant_id FROM gone)
  )
  SELECT tenant_id FROM gone
$$;
REVOKE ALL ON FUNCTION devagotchi.release_custom_host(text, text) FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_domains TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_handoffs TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.custom_hosts() TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.release_custom_host(text, text) TO devagotchi_hub;
  END IF;
END $$;
