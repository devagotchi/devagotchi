-- pgvector (POA&M 319; ADR 0005, search by meaning over tickets, notes and lessons; the database
-- screen, POA&M 211): the `vector` type, its distances and its indexes, made where this Postgres
-- server offers the extension and the role that migrates may add it (a superuser's step:
-- pgvector is not a trusted extension). Where it may not, on a server without pgvector or a
-- managed Postgres whose role cannot add it, nothing fails here: the hub starts all the same,
-- says why on /healthz (store.extensions) and on its database screen, turns off what needs it,
-- and adds it at a later start once it can (the store, at each start). No table. Add-only.
DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_available_extensions WHERE name = 'vector') THEN
    CREATE EXTENSION IF NOT EXISTS vector;
  END IF;
EXCEPTION WHEN insufficient_privilege THEN
  RAISE NOTICE 'pgvector is offered and this role may not add it: %', SQLERRM;
END $$;
