-- A customer's page in Cloud Admin (POA&M 51 and 77, the operator console's Customers): the staff's
-- notes about a customer, and a customer's space suspended and resumed by staff. Add-only.
--
-- Staff notes: dated lines the hub's staff keep about one customer's space, each with its author.
-- They are the staff's, never the customer's, so the customer's own scope (`devagotchi.tenant`)
-- opens none of them: row-level security is the wall, as the staff's permissions decide it
-- (`devagotchi.authz_can`, for the account the transaction acts as, `devagotchi.account`). Staff
-- holding customers:read see them; staff holding customers:manage write one, as themselves; only
-- its author deletes it. Every add and delete is a step on the hub's audit chain (its home
-- tenant's), never with the note's words.
CREATE TABLE devagotchi.tenancy_notes (
  id TEXT PRIMARY KEY CHECK (id ~ '^note_[a-z2-7]{16}$'),
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants (id) ON DELETE CASCADE,
  author TEXT NOT NULL CHECK (length(author) BETWEEN 1 AND 64),
  body TEXT NOT NULL CHECK (length(body) BETWEEN 1 AND 2000),
  created_at BIGINT NOT NULL
);
CREATE INDEX tenancy_notes_by_tenant ON devagotchi.tenancy_notes (tenant_id, created_at DESC);
ALTER TABLE devagotchi.tenancy_notes ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.tenancy_notes FORCE ROW LEVEL SECURITY;
CREATE POLICY staff_read ON devagotchi.tenancy_notes FOR SELECT
  USING (devagotchi.authz_can('customers:read'));
CREATE POLICY staff_write ON devagotchi.tenancy_notes FOR INSERT
  WITH CHECK (devagotchi.authz_can('customers:manage')
    AND author = current_setting('devagotchi.account', true));
CREATE POLICY author_delete ON devagotchi.tenancy_notes FOR DELETE
  USING (devagotchi.authz_can('customers:manage')
    AND author = current_setting('devagotchi.account', true));

-- A suspended space signs nobody in, answers no address and runs nothing: its
-- `tenancy_tenants.disabled_at` says since when, and each of its accounts that was on is switched
-- off with it (`disabled_at`) and marked here, so resuming the space switches exactly those back
-- on; an account switched off on its own stays off.
ALTER TABLE devagotchi.auth_accounts ADD COLUMN suspended BOOLEAN NOT NULL DEFAULT false;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, DELETE ON devagotchi.tenancy_notes TO devagotchi_hub;
  END IF;
END $$;
