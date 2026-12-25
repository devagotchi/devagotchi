-- API keys limited to named connections (connections gateway X3, identity): the account's
-- connections a key may call through the hub over HTTP, as a JSON list of connection names.
-- An empty list reaches none: a key calls a connection only if it names it. No secret here: the
-- key itself is kept only as its SHA-256, as before. Under the tenant's row-level security, as
-- the rest of the row. Add-only.
ALTER TABLE devagotchi.auth_api_keys ADD COLUMN connections TEXT NOT NULL DEFAULT '[]';
