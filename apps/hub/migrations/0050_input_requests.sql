-- Requests for input (agentic factory flow F4, input): one row per time an AI called an action
-- without what only its person can give, such as a service's key. The person answers on the
-- hub's own page, signed in as `account`, the account whose token or session started the
-- action; no other account may read or answer it. `action` is the action it finishes (its
-- tool's name, `connection_add`); `given` (JSON) is what the AI gave so far, never a secret;
-- `needs` (JSON) what is still asked, with each question; `state` is open or answered, and
-- only an open one before `expires_at` takes an answer. `answer` (JSON) is what answering
-- recorded and each secret as an AI may see it (its field, its label and when it was set),
-- never a secret's value: a secret goes from the page straight to the sealed store of the
-- action that takes it. A tenant's expired rows are deleted when its next request is made.
-- Under the tenant's row-level security, forced. Add-only.
CREATE TABLE devagotchi.input_requests (
  tenant_id TEXT NOT NULL,
  id TEXT NOT NULL,
  account TEXT NOT NULL,
  action TEXT NOT NULL,
  summary TEXT NOT NULL,
  given TEXT NOT NULL,
  needs TEXT NOT NULL,
  asked_by TEXT,
  state TEXT NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'answered')),
  answer TEXT,
  created_at BIGINT NOT NULL,
  expires_at BIGINT NOT NULL,
  answered_at BIGINT,
  PRIMARY KEY (tenant_id, id),
  FOREIGN KEY (tenant_id, account) REFERENCES devagotchi.auth_accounts (tenant_id, id)
);
CREATE INDEX input_requests_by_expiry ON devagotchi.input_requests (tenant_id, expires_at);
ALTER TABLE devagotchi.input_requests ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.input_requests FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.input_requests
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.input_requests TO devagotchi_hub;
  END IF;
END $$;
