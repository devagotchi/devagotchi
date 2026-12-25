-- Names (C13, .ai/dev/plans/cloud-edition.md, decision 5).

-- A tenant holds one username. Two taken by one tenant at the same moment conflict here, so the
-- second is refused (`tenancy::hosts::store::take_username`).
CREATE UNIQUE INDEX tenancy_hosts_one_username ON devagotchi.tenancy_hosts (tenant_id)
  WHERE kind = 'username';

-- Email is a sign-in identity and private: never a name. An account made while a sign-in's
-- verified email stood in for a missing name is called what any unnamed account is, until its
-- person names it (`identity::accounts::identities::UNNAMED`).
UPDATE devagotchi.auth_accounts a SET name = 'Your account'
WHERE lower(trim(a.name)) = lower(trim(a.email))
   OR EXISTS (
     SELECT 1 FROM devagotchi.auth_identities i
     WHERE i.account = a.id AND lower(trim(i.email)) = lower(trim(a.name))
   );
