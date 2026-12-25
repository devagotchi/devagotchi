-- Talk to an expert (POA&M 317; the feedback domain's requests, feedback/requests): what a visitor
-- of the site asked the service's staff for on its `/expert` page, kept until staff answer or close
-- it and for a year after (feedback/requests/service.rs prunes the older ones on each new request).
-- The site is the operator's, so the rows are the hub's, not a tenant's: no tenant column and no
-- row-level security, as content_items; who may read and answer them is `requests:read` and
-- `requests:answer` (authz), checked by the one gate before any query. Every change is on the hub's
-- audit chain (its home tenant's), never with the visitor's words or address. Add-only.
CREATE TABLE devagotchi.feedback_requests (
  id TEXT PRIMARY KEY CHECK (id ~ '^req_[0-9a-f]{16}$'),
  kind TEXT NOT NULL CHECK (kind IN ('setup', 'managed', 'own_server', 'question')),
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
  email TEXT NOT NULL CHECK (length(email) BETWEEN 3 AND 254),
  company TEXT CHECK (company IS NULL OR length(company) BETWEEN 1 AND 120),
  builds TEXT CHECK (builds IS NULL OR length(builds) BETWEEN 1 AND 300),
  message TEXT NOT NULL CHECK (length(message) BETWEEN 1 AND 4000),
  status TEXT NOT NULL CHECK (status IN ('new', 'answered', 'closed')),
  asked_at BIGINT NOT NULL,
  -- Who answered or closed it, and when.
  answered_by TEXT,
  answered_at BIGINT,
  -- What staff answered, and whether it went to the visitor by email.
  reply TEXT CHECK (reply IS NULL OR length(reply) BETWEEN 1 AND 4000),
  mailed BOOLEAN NOT NULL DEFAULT false,
  CHECK ((status = 'new') = (answered_by IS NULL AND answered_at IS NULL)),
  CHECK (status <> 'answered' OR reply IS NOT NULL),
  CHECK (NOT mailed OR status = 'answered')
);
CREATE INDEX feedback_requests_asked ON devagotchi.feedback_requests (asked_at DESC, id);
CREATE INDEX feedback_requests_done ON devagotchi.feedback_requests (status, answered_at);

-- Where requests came from in the last hour, for the page's limits: a keyed hash of the client's
-- network address (the hub's key, `Accounts::mac`), never the address, as auth_email_sends keeps
-- the sign-in links' senders. Rows older than an hour are deleted with each new request.
CREATE TABLE devagotchi.feedback_request_sources (
  source TEXT NOT NULL CHECK (source ~ '^[0-9a-f]{32}$'),
  at BIGINT NOT NULL
);
CREATE INDEX feedback_request_sources_at ON devagotchi.feedback_request_sources (source, at);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.feedback_requests TO devagotchi_hub;
    GRANT SELECT, INSERT, DELETE ON devagotchi.feedback_request_sources TO devagotchi_hub;
  END IF;
END $$;
