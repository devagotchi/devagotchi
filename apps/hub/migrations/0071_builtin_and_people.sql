-- The built-in account returns, and every person's account says who they are (ADR 0020; POA&M 87;
-- the operator, 2026-12-22: "the real goal is the default password saved and then their master
-- account created"). Add-only; it supersedes 0066's removal of the built-in account.
--
-- The built-in account: one per hub, made by the claim with the password the claimant chooses
-- there (never a shipped default), in the home tenant, holding the Admin role, signed in with the
-- username `admin`. Its password is reset only on the server (`devagotchi hub builtin-password`).
-- An account switched off by 0066 stays off: this column starts false for every row.
ALTER TABLE devagotchi.auth_accounts ADD COLUMN builtin BOOLEAN NOT NULL DEFAULT false;
CREATE UNIQUE INDEX auth_accounts_builtin ON devagotchi.auth_accounts (builtin) WHERE builtin;

-- A person's first and last name, each asked for apart (the display name stays `name`).
ALTER TABLE devagotchi.auth_accounts ADD COLUMN first_name TEXT
  CHECK (first_name IS NULL OR length(first_name) BETWEEN 1 AND 64);
ALTER TABLE devagotchi.auth_accounts ADD COLUMN last_name TEXT
  CHECK (last_name IS NULL OR length(last_name) BETWEEN 1 AND 64);

-- The age attestation: what the person attested (`18_or_older`, or `16_or_older` on a free plan),
-- the threshold that applied when they did, and when. Never a date of birth. All three together.
ALTER TABLE devagotchi.auth_accounts ADD COLUMN age_attested TEXT
  CHECK (age_attested IS NULL OR age_attested IN ('18_or_older', '16_or_older'));
ALTER TABLE devagotchi.auth_accounts ADD COLUMN age_threshold SMALLINT
  CHECK (age_threshold IS NULL OR age_threshold IN (16, 18));
ALTER TABLE devagotchi.auth_accounts ADD COLUMN age_attested_at BIGINT;
ALTER TABLE devagotchi.auth_accounts ADD CONSTRAINT auth_accounts_age_whole CHECK (
  (age_attested IS NULL) = (age_threshold IS NULL)
  AND (age_attested IS NULL) = (age_attested_at IS NULL)
);

-- Invite codes (Cloud Admin › Sign-ups › Invites): made by the operator, single or multi use, with
-- an expiry and an optional plan or early-adopter grant they give. Only each code's SHA-256 is
-- kept, with its last four characters to tell codes apart. While sign-ups are closed or early
-- access, a live code lets its holder in at once. The hub's own, not a tenant's: no row security,
-- as auth_role_links.
CREATE TABLE devagotchi.tenancy_invites (
  id TEXT PRIMARY KEY CHECK (id ~ '^inv_[a-z2-7]{16}$'),
  hash TEXT NOT NULL UNIQUE CHECK (hash ~ '^[0-9a-f]{64}$'),
  hint TEXT NOT NULL CHECK (length(hint) = 4),
  label TEXT NOT NULL DEFAULT '' CHECK (length(label) <= 80),
  -- NULL: as many uses as people, until it expires or is revoked.
  uses_max INTEGER CHECK (uses_max IS NULL OR uses_max >= 1),
  uses INTEGER NOT NULL DEFAULT 0 CHECK (uses >= 0 AND (uses_max IS NULL OR uses <= uses_max)),
  expires_at BIGINT,
  -- The plan its holder starts on (NULL: the site's default), held standard or comped (an
  -- early-adopter grant) for a cohort, until a day when it ends.
  plan TEXT CHECK (plan IS NULL OR length(plan) BETWEEN 1 AND 64),
  basis TEXT NOT NULL DEFAULT 'standard' CHECK (basis IN ('standard', 'comped')),
  cohort TEXT NOT NULL DEFAULT '' CHECK (length(cohort) <= 40),
  grant_ends_at BIGINT,
  created_by TEXT NOT NULL,
  created_at BIGINT NOT NULL,
  revoked_by TEXT,
  revoked_at BIGINT,
  CONSTRAINT tenancy_invites_grant_ends_comped CHECK (grant_ends_at IS NULL OR basis = 'comped')
);

-- Who used each invite, and when: the account, its tenant and the username it signed up with.
CREATE TABLE devagotchi.tenancy_invite_uses (
  invite_id TEXT NOT NULL REFERENCES devagotchi.tenancy_invites (id) ON DELETE CASCADE,
  account_id TEXT NOT NULL,
  tenant_id TEXT NOT NULL,
  username TEXT NOT NULL,
  used_at BIGINT NOT NULL,
  PRIMARY KEY (invite_id, account_id)
);

-- A person's answer to the one-time offer to make the same login on the suite's other products
-- (ADR 0006: through the sign-in issuer, Nomen as one OpenID Connect issuer): the issuer, yes or
-- no, the fields that would be sent, and when. Recorded only; nothing is sent from here yet.
-- Under its tenant's policy, as the passwords are.
CREATE TABLE devagotchi.auth_propagation (
  tenant_id TEXT NOT NULL,
  account_id TEXT NOT NULL,
  issuer TEXT NOT NULL CHECK (length(issuer) BETWEEN 1 AND 300),
  answer TEXT NOT NULL CHECK (answer IN ('yes', 'no')),
  fields TEXT NOT NULL,
  answered_at BIGINT NOT NULL,
  PRIMARY KEY (account_id, issuer),
  FOREIGN KEY (tenant_id, account_id) REFERENCES devagotchi.auth_accounts (tenant_id, id)
    ON DELETE CASCADE
);
ALTER TABLE devagotchi.auth_propagation ENABLE ROW LEVEL SECURITY;
ALTER TABLE devagotchi.auth_propagation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_only ON devagotchi.auth_propagation
  USING (tenant_id = current_setting('devagotchi.tenant', true))
  WITH CHECK (tenant_id = current_setting('devagotchi.tenant', true));

DO $$
BEGIN
  IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'devagotchi_hub') THEN
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_invites TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.tenancy_invite_uses TO devagotchi_hub;
    GRANT SELECT, INSERT, UPDATE, DELETE ON devagotchi.auth_propagation TO devagotchi_hub;
  END IF;
END $$;
