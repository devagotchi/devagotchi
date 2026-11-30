-- Identity, moving a guest account into a real one (connect-scopes-and-guest-merge plan, section B):
-- `merged_into` names the account a guest's machines, AI connections, boards and offers moved
-- into. It is a tombstone: the guest is disabled in the same transaction and nothing signs in
-- to it again. NULL for every account that was never moved. It names an account in another
-- tenant, so it references the account's id alone. Under the tenant's row-level security, as
-- the rest of the row. Add-only.
ALTER TABLE devagotchi.auth_accounts
  ADD COLUMN merged_into TEXT REFERENCES devagotchi.auth_accounts (id);
