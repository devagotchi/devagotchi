-- Telemetry, version 2 (`.ai/patterns/measurement.md`, the envelope; POA&M 62). Hub bookkeeping,
-- like telemetry_hub: no tenant's data, so no row-level security. Add-only.
--
-- This install's id: 32 hex, random, made when the hub first starts and tied to nothing else
-- (no name, address, hardware or account goes into it). Every record the hub emits carries it
-- (the envelope's `hub`), so the project's hub can count installs and how long they run. One row.
CREATE TABLE devagotchi.telemetry_install (
  one BOOLEAN PRIMARY KEY DEFAULT true CHECK (one),
  id TEXT NOT NULL DEFAULT replace(gen_random_uuid()::text, '-', '') CHECK (id ~ '^[0-9a-f]{32}$'),
  made_at BIGINT NOT NULL
);

-- On a receiving hub, the install each report came from, for Cloud Admin › Installation ›
-- Installs. NULL for a report kept before version 2.
ALTER TABLE devagotchi.telemetry_received
  ADD COLUMN install TEXT CHECK (install IS NULL OR install ~ '^[0-9a-f]{32}$');
CREATE INDEX telemetry_received_by_install ON devagotchi.telemetry_received (install, day);

-- How many boards this hub holds, every tenant's, as one number: the report says how many,
-- never whose or which. The boards are under row-level security by tenant, so the count is
-- made here and nothing else is answered. PL/pgSQL so the boards' table, which AgenticFF's own
-- migrations make, need not exist yet.
CREATE FUNCTION devagotchi.telemetry_boards()
RETURNS bigint LANGUAGE plpgsql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
BEGIN
  IF to_regclass('devagotchi.board_projects') IS NULL THEN
    RETURN 0;
  END IF;
  RETURN (SELECT count(*) FROM devagotchi.board_projects);
END;
$$;
REVOKE ALL ON FUNCTION devagotchi.telemetry_boards() FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.telemetry_install TO devagotchi_hub;
    GRANT EXECUTE ON FUNCTION devagotchi.telemetry_boards() TO devagotchi_hub;
  END IF;
END $$;
