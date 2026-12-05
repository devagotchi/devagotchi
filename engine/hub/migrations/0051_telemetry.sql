-- Telemetry (.ai/dev/plans/telemetry-and-feedback.md T2 to T4). Hub bookkeeping, like
-- hub_settings: no tenant's data, so no row-level security. Add-only.
--
-- machine_devices.platform: what a machine's link last said it runs on (`linux-x86_64`), only a
-- value the contracts' valid_platform accepts; NULL until a link says it.
ALTER TABLE devagotchi.machine_devices
  ADD COLUMN platform TEXT CHECK (platform IS NULL OR length(platform) <= 32);

-- When this hub first started with telemetry (the first send waits a day after it), and the
-- last audit line the counts below include. One row.
CREATE TABLE devagotchi.telemetry_hub (
  one BOOLEAN PRIMARY KEY DEFAULT true CHECK (one),
  started_at BIGINT NOT NULL,
  counted_seq BIGINT NOT NULL
);

-- What each UTC day's report is made from, folded in once an hour: `call` (key: tool and
-- outcome) and `account` (key: the account; only how many is reported) from the audit chain,
-- `client` (an AI client's family) and `plugin` (the plugin's version) from the calls this hub
-- served. Kept here only; deleted once past the report window.
CREATE TABLE devagotchi.telemetry_counts (
  day TEXT NOT NULL CHECK (day ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'),
  kind TEXT NOT NULL CHECK (kind IN ('call', 'account', 'client', 'plugin')),
  key TEXT NOT NULL CHECK (length(key) <= 160),
  count BIGINT NOT NULL CHECK (count >= 0),
  PRIMARY KEY (day, kind, key)
);

-- Each day's report as this hub made it, exactly as it is (or was) sent, and what sending did.
-- `id` is random for this report alone, so two reports of one hub cannot be joined. `state`:
-- waiting (not sent yet; `tries` and `answer` say the last failure), sent, or too_old (never
-- sent; past the window). A waiting report is deleted at a pass that finds telemetry off.
CREATE TABLE devagotchi.telemetry_reports (
  day TEXT PRIMARY KEY CHECK (day ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'),
  id TEXT NOT NULL CHECK (id ~ '^[0-9a-f]{32}$'),
  body TEXT NOT NULL CHECK (length(body) <= 65536),
  made_at BIGINT NOT NULL,
  state TEXT NOT NULL DEFAULT 'waiting' CHECK (state IN ('waiting', 'sent', 'too_old')),
  tries INTEGER NOT NULL DEFAULT 0 CHECK (tries >= 0),
  tried_at BIGINT,
  endpoint TEXT CHECK (endpoint IS NULL OR length(endpoint) <= 512),
  answer TEXT CHECK (answer IS NULL OR length(answer) <= 512)
);

-- Reports a receiving hub (telemetry.receive) took, by their id: a repeat replaces. Never the
-- sender's address.
CREATE TABLE devagotchi.telemetry_received (
  id TEXT PRIMARY KEY CHECK (id ~ '^[0-9a-f]{32}$'),
  day TEXT NOT NULL CHECK (day ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$'),
  body TEXT NOT NULL CHECK (length(body) <= 65536),
  received_at BIGINT NOT NULL
);
CREATE INDEX telemetry_received_by_day ON devagotchi.telemetry_received (day);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.telemetry_hub, devagotchi.telemetry_counts,
      devagotchi.telemetry_reports, devagotchi.telemetry_received TO devagotchi_hub;
  END IF;
END $$;
