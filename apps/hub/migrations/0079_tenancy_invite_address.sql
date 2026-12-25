-- The friendly address an invite proposes for the space it makes (POA&M 322): a label on the
-- hub's names (`grace-hopper` of `grace-hopper.hub.example.com`), lowercase, as an address's first
-- part is. Accepting the invite gives the space that label as its username address, in the same
-- transaction, where its plan includes one and nobody took the label meanwhile; otherwise the space
-- keeps its random address. A label is one space's, so only an invite used once carries one.
ALTER TABLE devagotchi.tenancy_invites
  ADD COLUMN address TEXT
    CHECK (address IS NULL OR (address = lower(address) AND length(address) BETWEEN 3 AND 63)),
  ADD CONSTRAINT tenancy_invites_address_once CHECK (address IS NULL OR uses_max = 1);
