-- Identity, the hub's own OAuth server: an AI connection lasts as long as the person chose
-- on the approval page (1, 8 or 24 hours), and no refresh carries it past that end.
-- `session_secs` is the code's chosen length; `family_ends_at` (unix seconds, like
-- `expires_at`) is the end of the token family the code made. NULL keeps the older rule
-- (no end but disuse): rows made before this, and `devagotchi login`'s device grants.
ALTER TABLE devagotchi.oauth_codes ADD COLUMN session_secs BIGINT CHECK (session_secs > 0);
ALTER TABLE devagotchi.oauth_tokens ADD COLUMN family_ends_at BIGINT;
