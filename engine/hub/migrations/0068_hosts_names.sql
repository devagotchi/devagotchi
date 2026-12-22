-- The service's own names (ADR 0011, `engine/hub/src/hosts`): every name and address the hub
-- answers to, what each is for, and what the last check of it found. Paths are the boundaries:
-- every part answers under its path on every name here (and on any IP address the server is
-- reached at); a name given a part also serves that part at its root, and the hub sends that
-- part's requests to it only once it is proven (its certificate valid, and its DNS here when the
-- server's address is known). Any name, any ending: none is written in the code. The hub's own,
-- not a tenant's: no tenant column; a tenant's own domains stay in `tenancy_hosts` (kind custom).
CREATE TABLE devagotchi.hosts_names (
  name TEXT PRIMARY KEY CHECK (name = lower(name) AND length(name) BETWEEN 1 AND 253),
  -- `name`: a host name; `address`: an IP address the server is reached at.
  kind TEXT NOT NULL CHECK (kind IN ('name', 'address')),
  -- The part it serves at its root: site, app, auth, mcp, api or ops. NULL: every part under its
  -- path and none at its root. One name a part; an address holds none.
  part TEXT CHECK (part IS NULL OR part IN ('site', 'app', 'auth', 'mcp', 'api', 'ops')),
  -- `install`: from the install's config (`DEVAGOTCHI_HUB_HOSTS`, the public URL, the public
  -- address), written again at every start if it is missing; `admin`: added in Cloud Admin.
  source TEXT NOT NULL CHECK (source IN ('install', 'admin')),
  -- What DNS answered at the last check: `here` (the server's address), `elsewhere`, `missing`
  -- (no address record), `unknown` (the server's own address is not set), `unchecked`.
  dns TEXT NOT NULL DEFAULT 'unchecked'
    CHECK (dns IN ('unchecked', 'here', 'elsewhere', 'missing', 'unknown')),
  -- What the last HTTPS check of it found: `valid` (a certificate a browser trusts), `untrusted`
  -- (one no browser trusts, such as the edge's own CA), `failed` (no answer over HTTPS).
  certificate TEXT NOT NULL DEFAULT 'unchecked'
    CHECK (certificate IN ('unchecked', 'valid', 'untrusted', 'failed')),
  message TEXT CHECK (message IS NULL OR length(message) <= 600),
  checked_at BIGINT,
  added_by TEXT NOT NULL,
  added_at BIGINT NOT NULL,
  CONSTRAINT hosts_names_address_has_no_part CHECK (kind = 'name' OR part IS NULL)
);
CREATE UNIQUE INDEX hosts_names_one_per_part ON devagotchi.hosts_names (part) WHERE part IS NOT NULL;

-- A session is bound to the name it was opened on (ADR 0011): its `host` is that name, an
-- address included, so the shortest it holds is an IPv6 address like `::1`.
ALTER TABLE devagotchi.auth_sessions DROP CONSTRAINT auth_sessions_host_check;
ALTER TABLE devagotchi.auth_sessions ADD CONSTRAINT auth_sessions_host_check
  CHECK (host IS NULL OR (host = lower(host) AND length(host) BETWEEN 1 AND 253));

-- A staff session (ADR 0011): the panel's own, in a cookie of its own, apart from the same
-- person's session as a customer, and short-lived.
ALTER TABLE devagotchi.auth_sessions ADD COLUMN staff BOOLEAN NOT NULL DEFAULT false;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.hosts_names TO devagotchi_hub;
  END IF;
END $$;
