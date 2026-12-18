-- Recovery codes (ai-operated-deployment A4, S5): NIST SP 800-63B-4's look-up secrets. Ten per
-- account, each 80 random bits, shown once to the person over their signed-in (or claiming)
-- session and kept here only as a SHA-256 hash; each signs in once; issuing a new set deletes the
-- old. The built-in account gets its set when the hub is claimed. Under its tenant's policy, as
-- the passwords are.
CREATE TABLE devagotchi.auth_recovery_codes (
  tenant_id TEXT NOT NULL,
  account_id TEXT NOT NULL,
  hash TEXT NOT NULL CHECK (hash ~ '^[0-9a-f]{64}$'),
  created_at BIGINT NOT NULL,
  used_at BIGINT,
  PRIMARY KEY (account_id, hash),
  FOREIGN KEY (tenant_id, account_id) REFERENCES devagotchi.auth_accounts (tenant_id, id)
    ON DELETE CASCADE
);
ALTER TABLE devagotchi.auth_recovery_codes ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.auth_recovery_codes FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.auth_recovery_codes
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_recovery_codes TO devagotchi_hub;
  END IF;
END $$;
