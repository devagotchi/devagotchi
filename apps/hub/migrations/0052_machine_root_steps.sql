-- Root steps (C6, plan .ai/dev/plans/root-steps.md): one command an AI asked to run as root on
-- a machine, which the account's person approved with a passkey or denied. Times are Unix
-- milliseconds. The statement and its signature are what the machine's root helper believes.
CREATE TABLE devagotchi.machine_root_steps (
  tenant_id TEXT NOT NULL REFERENCES devagotchi.tenancy_tenants(id),
  id TEXT NOT NULL CHECK (id ~ '^rs_[0-9a-f]{32}$'),
  account TEXT NOT NULL,
  client TEXT NOT NULL,
  machine TEXT NOT NULL,
  generation TEXT NOT NULL,
  -- What the person reads: the command line as asked, and the shell it runs in.
  command TEXT NOT NULL,
  shell TEXT NOT NULL,
  argv JSONB NOT NULL,
  cwd TEXT NOT NULL,
  timeout_ms BIGINT NOT NULL CHECK (timeout_ms > 0),
  -- SHA-256 of what is run, where and for whom: the same call asks for the same step.
  digest TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('waiting','approved','denied','expired','ran')),
  asked_at BIGINT NOT NULL,
  decided_at BIGINT,
  passkey TEXT,
  statement TEXT,
  signature TEXT,
  ended_at BIGINT,
  outcome TEXT,
  exit_code INTEGER,
  PRIMARY KEY (tenant_id, id),
  FOREIGN KEY (tenant_id, account) REFERENCES devagotchi.auth_accounts(tenant_id, id),
  CHECK (status NOT IN ('approved', 'ran') OR (statement IS NOT NULL AND passkey IS NOT NULL))
);
CREATE INDEX machine_root_steps_open ON devagotchi.machine_root_steps (tenant_id, account, digest)
  WHERE status IN ('waiting', 'approved');
ALTER TABLE devagotchi.machine_root_steps ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.machine_root_steps FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.machine_root_steps
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.machine_root_steps TO devagotchi_hub;
  END IF;
END $$;
