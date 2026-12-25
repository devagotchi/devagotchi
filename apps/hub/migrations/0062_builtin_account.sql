-- The built-in account (commercial-launch 1.7; operator, 2026-12-17: "they create the first
-- default password for the built in account, they then create their account"). A hosted hub's
-- claim makes it, with the password the founder chooses there, before their own account: one per
-- hub, the username `admin` (reserved for everyone else), the operator role, and a sign-in only
-- on the operations panel's own address, never on the product's public hosts
-- (identity/accounts/builtin). Add-only.
ALTER TABLE devagotchi.auth_accounts ADD COLUMN builtin BOOLEAN NOT NULL DEFAULT false;
CREATE UNIQUE INDEX auth_accounts_builtin ON devagotchi.auth_accounts (builtin) WHERE builtin;
