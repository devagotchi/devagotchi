-- The username lookup found nobody (0058, #396). In a SQL function a column wins over a
-- parameter of the same name, and `auth_accounts` has its own `name` (the person's name), so
-- `username = lower(name)` compared each username with that account's own name, lowercased:
-- no sign-in by username worked, and every name read as free. The parameter is now qualified by
-- the function's name, which no column can take (a replaced function keeps its parameter's
-- name). Same signature, so its callers and its grant stand.
CREATE OR REPLACE FUNCTION devagotchi.username_tenant(name text)
RETURNS text LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT tenant_id FROM auth_accounts WHERE username = lower(username_tenant.name)
$$;
