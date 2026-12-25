-- Identity, device authorization for a machine joining (free-edition plan, D2): a machine that
-- runs the one line without a join code asks for a device grant, its person approves the code
-- it shows on /device, and the approval becomes a one-time join code for that person's account.
-- `machine` is the name the machine asks to join as, shown on the approval page; NULL for every
-- other grant (`devagotchi login`), which alone may become tokens. Hub-wide, as the rest of the
-- row. Add-only.
ALTER TABLE devagotchi.oauth_devices ADD COLUMN machine TEXT;
