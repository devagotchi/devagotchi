-- One stream of what happened, per account (ADR 0008, sessions-and-events E1). Each row is one
-- event of one account:
--   kind     from the catalog (`events::model::Kind`);
--   subject  a machine, an ask or an app;
--   words    as the catalog writes them, so every surface (dashboard, phone, AI app, email)
--            says the same;
--   link     the event's one page.
-- `seq` orders the hub's events, and a reader keeps the last it read as its cursor. Append-only:
-- rows leave only with their account or by retention. A tenant's rows like the others: row-level
-- security, forced. Each insert notifies `devagotchi_events` so live readers wake (E3).
CREATE TABLE devagotchi.events_stream (
  seq BIGSERIAL PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  account TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (length(kind) BETWEEN 1 AND 64),
  subject TEXT NOT NULL DEFAULT '' CHECK (length(subject) <= 200),
  words TEXT NOT NULL CHECK (length(words) BETWEEN 1 AND 500),
  link TEXT CHECK (link IS NULL OR length(link) <= 500),
  at BIGINT NOT NULL,
  FOREIGN KEY (tenant_id, account) REFERENCES devagotchi.auth_accounts (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX events_stream_by_account ON devagotchi.events_stream (tenant_id, account, seq);
CREATE INDEX events_stream_by_age ON devagotchi.events_stream (at);
ALTER TABLE devagotchi.events_stream ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.events_stream FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.events_stream
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, DELETE ON devagotchi.events_stream TO devagotchi_hub;
    GRANT USAGE, SELECT ON SEQUENCE devagotchi.events_stream_seq_seq TO devagotchi_hub;
  END IF;
END $$;
