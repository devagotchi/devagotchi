-- Usernames (launch L12; operator, 2026-12-12: after the claim the owner gives "username, (we
-- will also make sure it is available on entering it), email, name, or obtain all of that via
-- google auth and have that properly write to postgres"). An account's username is lowercase
-- letters, digits and dashes, 3 to 32 of them, and one namespace across the hub: a name one
-- tenant holds is taken for every other. It signs in in place of the email. NULL until the
-- person chooses one. Add-only.
ALTER TABLE devagotchi.auth_accounts ADD COLUMN username TEXT
  CHECK (username IS NULL OR (username = lower(username) AND length(username) BETWEEN 3 AND 32));
CREATE UNIQUE INDEX auth_accounts_username ON devagotchi.auth_accounts (username)
  WHERE username IS NOT NULL;

-- The tenant a username belongs to, and nothing else: how a sign-in by username, and the check
-- that a name is free, find it before they can read the row.
CREATE FUNCTION devagotchi.username_tenant(name text)
RETURNS text LANGUAGE sql STABLE SECURITY DEFINER SET search_path = devagotchi, pg_temp AS $$
  SELECT tenant_id FROM auth_accounts WHERE username = lower(name)
$$;
REVOKE ALL ON FUNCTION devagotchi.username_tenant(text) FROM PUBLIC;

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT EXECUTE ON FUNCTION devagotchi.username_tenant(text) TO devagotchi_hub;
  END IF;
END $$;
