-- Plans and prices an operator keeps on the console (operator, 2026-12-11: UI driven, in
-- Postgres): when any row is here, these are the hub's plans in place of the site file's
-- (`site::SiteCell::set_plans`). Each row is one plan as the site file writes it (`site::model::Plan`,
-- JSON), in the order shown. Hub-wide rows, as hub_settings: no tenant, no row security.
CREATE TABLE devagotchi.tenancy_plans (
  id TEXT PRIMARY KEY,
  position INTEGER NOT NULL,
  plan JSONB NOT NULL,
  updated_at BIGINT NOT NULL,
  updated_by TEXT NOT NULL
);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_plans TO devagotchi_hub;
  END IF;
END $$;
