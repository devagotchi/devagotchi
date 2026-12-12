-- Comped plans and usage (increment 362, .ai/dev/plans/comped-plans-and-usage.md).
--
-- How each tenant holds its plan (tenancy/access/model.rs): `basis` is `standard` (the
-- operator's or the site's default, as before), `comped` (a plan given free) or `paid` (a
-- billing system set it). `cohort` groups tenants for the operator (`friends-and-family`),
-- `note` says why, and `ends_at` is when a comped plan ends (none: it does not); after it the
-- tenant is on the site's default plan. Every tenant there is keeps its plan, as `standard`.
ALTER TABLE devagotchi.tenancy_access ADD COLUMN basis TEXT NOT NULL DEFAULT 'standard'
  CHECK (basis IN ('standard', 'comped', 'paid'));
ALTER TABLE devagotchi.tenancy_access ADD COLUMN cohort TEXT NOT NULL DEFAULT '';
ALTER TABLE devagotchi.tenancy_access ADD COLUMN note TEXT NOT NULL DEFAULT '';
ALTER TABLE devagotchi.tenancy_access ADD COLUMN ends_at BIGINT;

-- What each tenant used, a UTC day (Unix seconds at midnight) and a tool at a time
-- (ops/analytics/store.rs): its MCP calls, those that failed, the arguments' and answers'
-- bytes, the answers' estimated tokens and the time they took. Counts only, never what a call
-- said. Hub-scoped like the other analytics_* tables (0009): the operator's own product data,
-- read across tenants on the operator's pages only. Kept.
CREATE TABLE devagotchi.analytics_usage (
  day BIGINT NOT NULL,
  tenant_id TEXT NOT NULL,
  tool TEXT NOT NULL,
  calls BIGINT NOT NULL DEFAULT 0,
  errors BIGINT NOT NULL DEFAULT 0,
  argument_bytes BIGINT NOT NULL DEFAULT 0,
  answer_bytes BIGINT NOT NULL DEFAULT 0,
  tokens BIGINT NOT NULL DEFAULT 0,
  duration_ms BIGINT NOT NULL DEFAULT 0,
  PRIMARY KEY (day, tenant_id, tool)
);
CREATE INDEX analytics_usage_by_tenant ON devagotchi.analytics_usage (tenant_id, day);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.analytics_usage TO devagotchi_hub;
  END IF;
END $$;
