-- What the hub measures of itself, kept in its own Postgres (`.ai/ops/patterns/measurement.md`;
-- platform-foundations T1, F2, F4): Cloud Admin › Service reads it, with no outside collector.
-- Hub bookkeeping, like telemetry_hub: no tenant's rows. A trace and an error name the account and
-- space they served by id only (never a name, an address or anything typed), and only staff the
-- access matrix lets in read them, through `ops::observe` (row-level security by permission on
-- these tables is platform-foundations R3's last part, not built). Each table is pruned by age.

-- Each minute's measurements, as each hub process's in-process reader of its OpenTelemetry
-- metrics collected them: a histogram's count, sum and bucket counts (its bounds with it), a
-- counter's increase, a level's value. Kept 2 days.
CREATE TABLE devagotchi.observe_minutes (
  minute BIGINT NOT NULL,
  -- The process that measured it: random, made when it started.
  process TEXT NOT NULL CHECK (process ~ '^[0-9a-f]{8,32}$'),
  metric TEXT NOT NULL CHECK (length(metric) BETWEEN 1 AND 96),
  -- Its attributes as JSON, keys in order: bounded values only (a route template, a tool, a code).
  series TEXT NOT NULL CHECK (length(series) BETWEEN 2 AND 1024),
  -- `histogram`, `sum` (a counter: its increase that minute) or `level` (a gauge, a pool's count).
  kind TEXT NOT NULL CHECK (kind IN ('histogram', 'sum', 'level')),
  count BIGINT NOT NULL DEFAULT 0,
  sum DOUBLE PRECISION NOT NULL DEFAULT 0,
  bounds TEXT NOT NULL DEFAULT '',
  buckets TEXT NOT NULL DEFAULT '',
  value DOUBLE PRECISION NOT NULL DEFAULT 0,
  PRIMARY KEY (minute, process, metric, series)
);
CREATE INDEX observe_minutes_by_metric ON devagotchi.observe_minutes (metric, minute);

-- Each hour's, from its minutes once it is over: every process's added up (a level: the sum of
-- the processes' levels, averaged over the hour's minutes in `sum` / `count`, the last in
-- `value`). Kept 35 days, so the 28-day objectives read from it.
CREATE TABLE devagotchi.observe_hours (
  hour BIGINT NOT NULL,
  metric TEXT NOT NULL CHECK (length(metric) BETWEEN 1 AND 96),
  series TEXT NOT NULL CHECK (length(series) BETWEEN 2 AND 1024),
  kind TEXT NOT NULL CHECK (kind IN ('histogram', 'sum', 'level')),
  count BIGINT NOT NULL DEFAULT 0,
  sum DOUBLE PRECISION NOT NULL DEFAULT 0,
  bounds TEXT NOT NULL DEFAULT '',
  buckets TEXT NOT NULL DEFAULT '',
  value DOUBLE PRECISION NOT NULL DEFAULT 0,
  PRIMARY KEY (hour, metric, series)
);
CREATE INDEX observe_hours_by_metric ON devagotchi.observe_hours (metric, hour);

-- Each request or MCP call that was refused or failed: its code, where (a route template or a
-- tool), its status, and the request id that finds its trace. Kept 14 days, at most 200,000.
CREATE TABLE devagotchi.observe_errors (
  id BIGSERIAL PRIMARY KEY,
  at_ms BIGINT NOT NULL,
  request_id TEXT NOT NULL CHECK (length(request_id) BETWEEN 1 AND 64),
  surface TEXT NOT NULL CHECK (surface IN ('http', 'mcp')),
  -- The route template (`/api/v1/ops/installs`) or the tool's name; never a path.
  place TEXT NOT NULL CHECK (length(place) BETWEEN 1 AND 200),
  code TEXT NOT NULL CHECK (length(code) BETWEEN 1 AND 64),
  domain TEXT NOT NULL CHECK (length(domain) BETWEEN 1 AND 48),
  status INTEGER NOT NULL,
  account TEXT CHECK (account IS NULL OR length(account) <= 80),
  tenant TEXT CHECK (tenant IS NULL OR length(tenant) <= 80)
);
CREATE INDEX observe_errors_at ON devagotchi.observe_errors (at_ms DESC);
CREATE INDEX observe_errors_by_request ON devagotchi.observe_errors (request_id);

-- Recent requests' traces, kept as the diagnostic level says (every error and slow one, a sample
-- of the rest, every one of an account at level 2 or while the hub is at level 3): their spans and
-- log lines as JSON, scrubbed as the log is. Kept 3 days, at most 20,000.
CREATE TABLE devagotchi.observe_traces (
  request_id TEXT PRIMARY KEY CHECK (length(request_id) BETWEEN 1 AND 64),
  at_ms BIGINT NOT NULL,
  duration_us BIGINT NOT NULL,
  method TEXT NOT NULL CHECK (length(method) <= 16),
  route TEXT CHECK (route IS NULL OR length(route) <= 200),
  status INTEGER NOT NULL,
  account TEXT CHECK (account IS NULL OR length(account) <= 80),
  tenant TEXT CHECK (tenant IS NULL OR length(tenant) <= 80),
  -- Why it was kept: `error`, `slow`, `sampled`, `advanced` (level 2) or `debug` (level 3).
  kept TEXT NOT NULL CHECK (kept IN ('error', 'slow', 'sampled', 'advanced', 'debug')),
  spans TEXT NOT NULL,
  lines TEXT NOT NULL,
  dropped INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX observe_traces_at ON devagotchi.observe_traces (at_ms);

-- The diagnostic levels with an end time (measurement.md): level 2 for one account (by the person
-- for themselves, or by staff with `support:access` for a customer; at most 24 hours), level 3 for
-- the whole hub (by an operator; at most 1 hour). Each turned on and off on the home tenant's
-- chain. Kept 90 days after it ends.
CREATE TABLE devagotchi.observe_levels (
  id BIGSERIAL PRIMARY KEY,
  level SMALLINT NOT NULL CHECK (level IN (2, 3)),
  account TEXT CHECK (account IS NULL OR length(account) <= 80),
  turned_on_by TEXT NOT NULL CHECK (length(turned_on_by) BETWEEN 1 AND 80),
  started_at BIGINT NOT NULL,
  ends_at BIGINT NOT NULL,
  ended_at BIGINT,
  ended_by TEXT CHECK (ended_by IS NULL OR length(ended_by) <= 80),
  CHECK ((level = 2) = (account IS NOT NULL)),
  CHECK (ends_at > started_at),
  CHECK (ends_at - started_at <= CASE level WHEN 2 THEN 86400 ELSE 3600 END)
);
CREATE INDEX observe_levels_open ON devagotchi.observe_levels (ends_at) WHERE ended_at IS NULL;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.observe_minutes, devagotchi.observe_hours,
      devagotchi.observe_errors, devagotchi.observe_traces, devagotchi.observe_levels TO devagotchi_hub;
    GRANT USAGE, SELECT ON SEQUENCE devagotchi.observe_errors_id_seq, devagotchi.observe_levels_id_seq
      TO devagotchi_hub;
  END IF;
END $$;
