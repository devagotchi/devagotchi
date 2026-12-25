-- Feature flags (ADR 0027 point 1, platform-foundations F1, `.ai/patterns/measurement.md`): whether
-- something is on for a caller's context. Each flag is declared by the domain that owns it, in its
-- code (its key, kind, type, default and the rules it ships with: engine/hub/src/flags/model.rs
-- lists them); what is kept here is only what the service's staff set on top of that, through
-- settings' one save path (`settings:manage`), each change a step on the home tenant's chain
-- (`flags.changed`) and announced on `devagotchi_flags_changed` so every hub process reads it again.
--
-- Hub-wide, like hub_settings: the hub reads every row for every request's evaluation, before it
-- knows who is asking, and no tenant's data is here (a rule may name a tenant or an account, as a
-- grant does), so there is no row-level security. A flag the code no longer declares keeps its row
-- until someone clears it; the evaluator ignores it.
CREATE TABLE devagotchi.flags_rules (
  key TEXT PRIMARY KEY CHECK (key ~ '^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$'),
  -- The rules, first match wins, as JSON: [{"when": [{"edition": "hosted"}], "value": false}].
  rules TEXT NOT NULL CHECK (length(rules) BETWEEN 2 AND 65536),
  changed_by TEXT NOT NULL,
  changed_at BIGINT NOT NULL
);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.flags_rules TO devagotchi_hub;
  END IF;
END $$;

-- Who may sign up was the setting `tenancy.sign_up` (hub_settings, Cloud Admin › Sign-ups); it is
-- the ops flag of that key now (engine/hub/src/tenancy/access/model.rs, SIGN_UP), with the flag's
-- words. A rule chosen is kept as staff's rule for everyone, by whoever chose it and when, and the
-- setting's row goes, so nothing reads the old one. An empty value meant "the site's own": the
-- site keeps no rule now, so it is the flag's own default (invite only on the hosted service's
-- builds). The one row of hub_settings this removes is the setting that moved.
INSERT INTO devagotchi.flags_rules (key, rules, changed_by, changed_at)
  SELECT 'tenancy.sign_up',
         '[{"when":[],"value":"' || CASE value
           WHEN 'closed' THEN 'invite_only'
           WHEN 'early_access' THEN 'waiting_list'
           ELSE 'open'
         END || '"}]',
         updated_by, updated_at
  FROM devagotchi.hub_settings
  WHERE key = 'tenancy.sign_up' AND value IN ('closed', 'early_access', 'open');
DELETE FROM devagotchi.hub_settings WHERE key = 'tenancy.sign_up';
