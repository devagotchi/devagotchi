-- One stream of what happened, per account (ADR 0008, sessions-and-events E1). Each row is one
-- event of one account, kept as facts, not as a sentence (its words are written as it is read,
-- `events::model::worded`):
--   kind        from the catalog (`events::model::Kind`);
--   actor_*     who acted: a machine, the person, an AI app or the hub, by a lasting id and
--               its name when it acted;
--   subject_*   the ask or the operation it is about, when it is about one;
--   session     the MCP session it came through, as a label (never the session's id);
--   client      the AI client it came through;
--   facts       the kind's own facts (an exit code), never a command line or what a person
--               typed;
--   link        the event's one page.
-- `seq` orders an account's events, and a reader keeps the last it read as its cursor. A
-- sequence is drawn as a row is inserted, not as it commits, so two appends for one account
-- could commit out of order and a reader past the later one would never see the earlier one.
-- Each append therefore holds its account's advisory lock until it commits
-- (`events::store::append_in`): within an account, commit order is `seq` order. A reader across
-- accounts would need the transaction id as well (`pg_current_xact_id`); none reads that way.
-- Append-only: rows leave only with their account or by retention. A tenant's rows like the
-- others: row-level security, forced. Each append notifies `devagotchi_events` with ids only, a
-- hint for live readers (E3), which read the rows themselves.
-- Corrected before any release carried it (increment 412): it first kept the words and no actor.
CREATE TABLE devagotchi.events_stream (
  seq BIGSERIAL PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  account TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (length(kind) BETWEEN 1 AND 64),
  actor_kind TEXT NOT NULL CHECK (actor_kind IN ('machine', 'person', 'ai', 'system')),
  actor_id TEXT NOT NULL CHECK (length(actor_id) <= 200),
  actor_name TEXT NOT NULL CHECK (length(actor_name) <= 200),
  subject_id TEXT CHECK (subject_id IS NULL OR length(subject_id) <= 200),
  subject_name TEXT CHECK (subject_name IS NULL OR length(subject_name) <= 200),
  session TEXT CHECK (session IS NULL OR length(session) <= 64),
  client TEXT CHECK (client IS NULL OR length(client) <= 200),
  facts JSONB NOT NULL DEFAULT '{}'::jsonb
    CHECK (jsonb_typeof(facts) = 'object' AND octet_length(facts::text) <= 4096),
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
