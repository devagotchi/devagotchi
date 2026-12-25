-- Step-up for a signed-in person's own passkeys (ADR 0020 point 6: passkeys offered after
-- sign-up). A secured account adds a passkey, or removes one, only from a session that confirmed
-- the account's password again within the last few minutes (`identity::accounts::stepup`,
-- STEP_UP_SECS): `confirmed_at` is when it last did, in Unix seconds; NULL until it does. The
-- session's own row, so it ends with the session and is the same tenant's, under the table's
-- row-level security.
ALTER TABLE devagotchi.auth_sessions ADD COLUMN confirmed_at BIGINT;
