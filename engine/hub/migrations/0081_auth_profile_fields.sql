-- Which fields each kind of account is asked (POA&M 325; the operator, 2026-12-25: no hardcoding,
-- the established commercial process): a declarative account profile, as Keycloak's declarative
-- User Profile, Clerk's sign-up fields and Auth0's custom sign-up fields keep one. Each field of a
-- kind of account (every customer, the customers of one plan, staff) is required, asked (optional)
-- or not asked. What the code declares is the default (engine/hub/src/identity/profile/fields/
-- model.rs: today's rule, every field required of a customer, no age asked of staff) and which
-- fields are locked; what is kept here is only what the service's staff set on top of that in
-- Cloud Admin › Settings › Sign-up fields (`settings:manage`), each change a step on the home
-- tenant's chain (`identity.fields_changed`).
--
-- Hub-wide, like hub_settings and flags_rules: the hub reads it before it knows whose space an
-- account will be, and no tenant's data is here, so there is no row-level security. A row for a
-- plan the site no longer offers is left until someone clears it; nothing reads it.
CREATE TABLE devagotchi.auth_profile_fields (
  kind TEXT NOT NULL CHECK (kind IN ('customer', 'staff')),
  -- The plan whose customers this row is for; empty: every customer (or staff, who have none).
  plan TEXT NOT NULL DEFAULT '' CHECK (length(plan) <= 64),
  field TEXT NOT NULL CHECK (field IN ('first_name', 'last_name', 'username', 'email', 'age')),
  ask TEXT NOT NULL CHECK (ask IN ('required', 'asked', 'not_asked')),
  changed_by TEXT NOT NULL,
  changed_at BIGINT NOT NULL,
  PRIMARY KEY (kind, plan, field),
  CHECK (kind = 'customer' OR plan = '')
);

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_profile_fields TO devagotchi_hub;
  END IF;
END $$;
