-- Permissions and roles (platform-foundations D4; the operator, 2026-12-17: "full RBAC support
-- where we have postgres fully utilized"). A permission is `domain:action` and lives in the hub's
-- code (engine/hub/src/authz/model.rs), the one list; a role is a named set of them, kept here,
-- built in (synced from the code at every start) or made by an operator; a grant gives one account
-- one role, until a time or for good. The owner holds every permission without a grant.
--
-- `devagotchi.authz_can(permission)` answers for the account the transaction acts as
-- (`devagotchi.account`, set beside `devagotchi.tenant`), so row-level security can ask it too.
--
-- The staff roles of 0056 move in: operator becomes Admin, staff Read-only, and `auth_roles` goes.
-- A role link names the role it gives by its id here.
CREATE TABLE devagotchi.authz_roles (
  id TEXT PRIMARY KEY CHECK (id ~ '^[a-z0-9-]{1,48}$'),
  scope TEXT NOT NULL CHECK (scope IN ('hub', 'tenant')),
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 60),
  description TEXT NOT NULL DEFAULT '' CHECK (length(description) <= 300),
  builtin BOOLEAN NOT NULL DEFAULT false,
  created_by TEXT NOT NULL,
  created_at BIGINT NOT NULL
);

CREATE TABLE devagotchi.authz_role_permissions (
  role_id TEXT NOT NULL REFERENCES devagotchi.authz_roles (id) ON DELETE CASCADE,
  permission TEXT NOT NULL CHECK (permission ~ '^[a-z][a-z-]*:[a-z][a-z-]*$'),
  PRIMARY KEY (role_id, permission)
);

CREATE TABLE devagotchi.authz_grants (
  account_id TEXT NOT NULL REFERENCES devagotchi.auth_accounts (id) ON DELETE CASCADE,
  role_id TEXT NOT NULL REFERENCES devagotchi.authz_roles (id) ON DELETE CASCADE,
  granted_by TEXT NOT NULL,
  granted_at BIGINT NOT NULL,
  expires_at BIGINT CHECK (expires_at IS NULL OR expires_at > granted_at),
  PRIMARY KEY (account_id, role_id)
);
CREATE INDEX authz_grants_role ON devagotchi.authz_grants (role_id);

-- The two roles today's holders move into; every built-in role and its permissions are synced
-- from the code when the hub starts.
INSERT INTO devagotchi.authz_roles (id, scope, name, builtin, created_by, created_at) VALUES
  ('admin', 'hub', 'Admin', true, 'migration', 0),
  ('read-only', 'hub', 'Read-only', true, 'migration', 0);

INSERT INTO devagotchi.authz_grants (account_id, role_id, granted_by, granted_at)
  SELECT account_id, CASE role WHEN 'operator' THEN 'admin' ELSE 'read-only' END, granted_by, granted_at
  FROM devagotchi.auth_roles
  ON CONFLICT DO NOTHING;
DROP TABLE devagotchi.auth_roles;

ALTER TABLE devagotchi.auth_role_links DROP CONSTRAINT IF EXISTS auth_role_links_role_check;
UPDATE devagotchi.auth_role_links
  SET role = CASE role WHEN 'operator' THEN 'admin' WHEN 'staff' THEN 'read-only' ELSE role END;
ALTER TABLE devagotchi.auth_role_links
  ADD CONSTRAINT auth_role_links_role FOREIGN KEY (role) REFERENCES devagotchi.authz_roles (id)
  ON DELETE CASCADE;

-- Whether the account this transaction acts as holds `permission`: the owner always; anyone else
-- through a grant that has not run out. Security definer, so it reads the owner flag past the
-- accounts' tenant policy; it answers a yes or a no and nothing else.
CREATE FUNCTION devagotchi.authz_can(permission text)
RETURNS boolean LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT coalesce(current_setting('devagotchi.account', true), '') <> '' AND (
    EXISTS (
      SELECT 1 FROM auth_accounts
      WHERE id = current_setting('devagotchi.account', true) AND owner = 1
    )
    OR EXISTS (
      SELECT 1 FROM authz_grants g
      JOIN authz_role_permissions p ON p.role_id = g.role_id
      WHERE g.account_id = current_setting('devagotchi.account', true)
        AND (g.expires_at IS NULL OR g.expires_at > extract(epoch FROM now())::bigint)
        AND p.permission = authz_can.permission
    )
  )
$$;
REVOKE ALL ON FUNCTION devagotchi.authz_can(text) FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.authz_roles TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.authz_role_permissions TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.authz_grants TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.authz_can(text) TO devagotchi_hub;
  END IF;
END $$;
