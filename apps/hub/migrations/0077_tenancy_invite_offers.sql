-- An invite sent to a person (POA&M 316): the address it is for (one person, one use), the team's
-- note on it, the offers it carries, how it went out and when its link was first opened; and,
-- once accepted, the offers kept on the tenant that accepted it. Each offer is a coupon's terms as a
-- payment provider takes them (Stripe's: `percent_off`, `duration` once, repeating with
-- `duration_in_months`, or forever) and its label, a JSON array of
-- `{percent_off, duration, months, label}`. This core keeps them; the commercial edition's billing
-- applies them (ADR 0007).
ALTER TABLE devagotchi.tenancy_invites
  ADD COLUMN email TEXT CHECK (email IS NULL OR length(email) BETWEEN 3 AND 254),
  ADD COLUMN note TEXT NOT NULL DEFAULT '' CHECK (length(note) <= 2000),
  ADD COLUMN offers TEXT NOT NULL DEFAULT '[]' CHECK (jsonb_typeof(offers::jsonb) = 'array'),
  -- `email` when the hub mailed it, `link` when staff were shown it to hand over.
  ADD COLUMN sent_via TEXT CHECK (sent_via IS NULL OR sent_via IN ('email', 'link')),
  ADD COLUMN sent_at BIGINT,
  ADD COLUMN opened_at BIGINT,
  ADD CONSTRAINT tenancy_invites_email_once CHECK (email IS NULL OR uses_max = 1);

-- The offers a tenant took with the invite it accepted, for billing to read.
ALTER TABLE devagotchi.tenancy_access
  ADD COLUMN offers_invite TEXT,
  ADD COLUMN offers TEXT NOT NULL DEFAULT '[]' CHECK (jsonb_typeof(offers::jsonb) = 'array');
