-- No built-in account (operator, 2026-12-19: "the built in password is pointless"). A fresh
-- server is claimed as current self-hosted products do it (.ai/dev/plans/ai-operated-deployment.md,
-- "First run, as others do it"): a one-time setup code from the install, then the person's own
-- owner account; no default account. Recovery codes existed only for the built-in account.
--
-- A built-in account a claim made is switched off, not deleted (rows of its own may point at it):
-- its sign-ins, sessions and role go, and it is disabled. Like 0054, this runs past the tenants'
-- policies, as every migration does.
DROP TABLE devagotchi.auth_recovery_codes;
DELETE FROM devagotchi.authz_grants
  WHERE account_id IN (SELECT id FROM devagotchi.auth_accounts WHERE builtin);
DELETE FROM devagotchi.auth_sessions
  WHERE account IN (SELECT id FROM devagotchi.auth_accounts WHERE builtin);
DELETE FROM devagotchi.auth_passwords
  WHERE account_id IN (SELECT id FROM devagotchi.auth_accounts WHERE builtin);
UPDATE devagotchi.auth_accounts
  SET disabled_at = COALESCE(disabled_at, EXTRACT(EPOCH FROM now())::BIGINT)
  WHERE builtin;
DROP INDEX devagotchi.auth_accounts_builtin;
ALTER TABLE devagotchi.auth_accounts DROP COLUMN builtin;
