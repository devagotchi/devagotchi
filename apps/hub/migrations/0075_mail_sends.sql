-- Mail as one domain (POA&M 241, notify/mail): every message the hub sends, kept so the operator
-- sees what went out and what failed (Cloud Admin › Settings › Email). The recipient is kept
-- masked (its first letter and its domain), never whole; the provider's words are scrubbed of
-- every secret and of the recipient's address before they are kept. The hub's own, not a
-- tenant's: no tenant column, as providers_accounts. Only the newest are kept (notify/mail/store.rs).
CREATE TABLE devagotchi.mail_sends (
  id BIGSERIAL PRIMARY KEY,
  at BIGINT NOT NULL,
  purpose TEXT NOT NULL CHECK (purpose ~ '^[a-z_]{1,32}$'),
  provider TEXT NOT NULL CHECK (length(provider) BETWEEN 1 AND 80),
  recipient TEXT NOT NULL CHECK (length(recipient) BETWEEN 1 AND 260),
  ok BOOLEAN NOT NULL,
  failure TEXT CHECK (failure IS NULL OR failure ~ '^[a-z_]{1,32}$'),
  message TEXT CHECK (message IS NULL OR length(message) <= 600)
);
CREATE INDEX mail_sends_at ON devagotchi.mail_sends (at DESC, id DESC);

-- The mail server `/admin` kept (hub-settings M3) is gone: mail goes through the email provider in
-- use, or the install's own server. Its address, its sealed password and its switch go with it;
-- `mail.from` and `mail.per_address_per_hour` stay, as the live settings of the same names.
DELETE FROM devagotchi.hub_settings
  WHERE key IN ('mail.smtp_url', 'mail.sealed_password', 'mail.enabled');

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, DELETE ON devagotchi.mail_sends TO devagotchi_hub;
    GRANT USAGE, SELECT ON SEQUENCE devagotchi.mail_sends_id_seq TO devagotchi_hub;
  END IF;
END $$;
