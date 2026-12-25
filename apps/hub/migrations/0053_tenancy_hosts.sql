-- Tenant addresses (C12, .ai/dev/plans/cloud-edition.md): each tenant's host names on a hosted
-- hub. A host is lowercase and is the key. A label (the host's first part) is one namespace
-- across every suffix the hub lists (`tenancy.domains`): a name taken on one is taken on all.
-- A custom domain (C15) is a host of its own kind with no label of the namespace.
CREATE TABLE devagotchi.tenancy_hosts (
  host TEXT PRIMARY KEY CHECK (host = lower(host) AND length(host) BETWEEN 4 AND 253),
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants(id),
  kind TEXT NOT NULL CHECK (kind IN ('random', 'username', 'custom')),
  label TEXT,
  suffix TEXT,
  created_at BIGINT NOT NULL,
  CHECK ((kind = 'custom') = (label IS NULL AND suffix IS NULL))
);
CREATE UNIQUE INDEX tenancy_hosts_label ON devagotchi.tenancy_hosts (label) WHERE label IS NOT NULL;
CREATE INDEX tenancy_hosts_tenant ON devagotchi.tenancy_hosts (tenant_id, created_at);
ALTER TABLE devagotchi.tenancy_hosts ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.tenancy_hosts FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.tenancy_hosts
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

-- The tenant a request's host belongs to, and nothing else: how the hub finds the tenant before
-- it can read the row.
CREATE FUNCTION devagotchi.host_tenant(name text)
RETURNS text LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT tenant_id FROM tenancy_hosts WHERE host = name
$$;
REVOKE ALL ON FUNCTION devagotchi.host_tenant(text) FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_hosts TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.host_tenant(text) TO devagotchi_hub;
  END IF;
END $$;
