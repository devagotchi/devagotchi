-- Where each browser session was opened (sign-in-and-sessions S1): the browser's user agent as it
-- said it, and the address it came from (read through `tenancy.trusted_proxies`), so a person
-- sees where they are signed in and ends what they do not recognise. Kept with the session and
-- gone with it. Sessions opened before this have neither.
ALTER TABLE devagotchi.auth_sessions ADD COLUMN user_agent TEXT
  CHECK (user_agent IS NULL OR length(user_agent) <= 400);
ALTER TABLE devagotchi.auth_sessions ADD COLUMN address TEXT
  CHECK (address IS NULL OR length(address) <= 64);
