---
status: accepted
areas: [hub-identity, hub-tenancy, deploy, ui, product]
date: 2026-12-22
supersedes: migration 0066 (the built-in account's removal, 2026-12-19)
---

# ADR 0020: The built-in account returns, beside the person's own master account

## Context and problem statement

On 2026-12-19 the built-in account was removed (commit a2021ebd, migration 0066): a fresh server
was claimed with a setup code and the claimant's own owner account, "as current self-hosted
products do it". Three weeks of claims since left the operator with a hub that never supported
other users, sign-ups or invite codes, and a claim link that died or pointed at the wrong name
(on 2026-12-22 the command line printed `preview.devagotchi.com`).

The operator's words, 2026-12-22, on which this is accepted:

- "the AI should paste this link where it will, the claim code showing regardless, this is
  ephemeral ... expire in one hour ... easy for the AI to trigger a new claim instance if they
  get tied up";
- "the real goal is the default password saved and then their master account created, both
  username and email will work with password, that is the first and they can evolve to
  MFA/passwordless after but the password is critical for both the built in";
- "we require both [username and email], first and last name, email, over 18 years of age, 16
  for free tier";
- "once we get the app initially setup we can have it so the app asks if they want to have an
  account propagated";
- sign-up with invite codes, and sign-ups not open on a fresh commercial install.

## Considered options

1. **Setup code, then the person's own owner account only** (0066, as Portainer, Coolify and Home
   Assistant do). Nothing keeps the hub operable once that one account is lost or locked but a
   shell on the server.
2. **A shipped default password** (the older GitLab and Grafana pattern). Refused: a default
   password is a known password on every new server until someone changes it.
3. **A built-in account whose password the claimant sets on the claim page, then the person's own
   master account** (chosen). The way back in is a password only the claimant chose, kept apart
   from the person's own account, and reset only from the server.

## Decision outcome

Option 3.

1. **The built-in account returns.** One per hub (`auth_accounts.builtin`, migration 0071), in
   the home tenant, with the username `admin` (reserved for everyone else) and a login under
   `.invalid` that no mail reaches. Its password is set on the claim page by whoever holds the
   claim link: never a shipped default, held to the same strength check every new password is
   (NIST SP 800-63B-4: a length floor, no composition rules, common and expected values refused).
   It is recoverable by the server's command line only (`devagotchi hub builtin-password
   --password-stdin`), never by email.
2. **Then the person's own master account.** On the same claim page, signed in as the built-in
   account, the person makes their master account: it owns the hub (`owner`), and is what they
   sign in with every day. `devagotchi hub owner` still gives it a new sign-in from the server.
3. **The claim link lives one hour and works once.** `auth.tokens.claim_secs` is one hour; the
   code is spent the moment the built-in account is made. `devagotchi hub claim-link` prints the
   live one, or a fresh one past its hour or with `--new`. The link is written on the hub's proven
   sign-in name (ADR 0011's list: sign-in's proven name, else the app's, else the site's, else the
   server's IP address), never a configured name that may point elsewhere.
4. **The claim link is exposed by design.** It is the person's: the installing AI pastes it to them
   in the chat, now. Every place an AI reads it says so in plain words: the installer's output,
   the command line, the hub's log, `/.well-known/devagotchi.json` (beside `claim`, which names the
   page, never the code), `deploy/SETUP.md` rule 4 and `deploy/setup.json`, and the plugins'
   connect skill. An accepted risk: whoever holds the link within its hour claims the hub, as
   whoever reads the log could before.
5. **Every account says who its person is.** A username AND an email, both required, either
   signing in with the password; a first and a last name; an age attestation, 18 or older, or 16
   or older on the free tier (the plan the person signs up to; `site.json` marks the free plan
   `"free": true`; the master account and staff are held to 18). The attestation is kept as what
   was attested, the threshold that applied and when: never a date of birth. Someone under the
   threshold is refused in plain words and nothing is saved. An existing account without these
   is asked for them at its next sign-in (the profile gate, `/welcome`).
6. **MFA and passwordless are offered after, never required first:** a card on the person's Home
   once they are in.
7. **Account propagation is an offer with a seam.** Once the account is complete, Home offers once
   to make the same login on the suite's other products, through the sign-in issuer the hub
   already trusts (ADR 0006: Nomen, one OpenID Connect issuer). The offer shows what would be sent
   (username, email, names; never the password) and records the answer; making the login at the
   issuer is the issuer's provisioning, not called from here yet. With no issuer configured there
   is no offer.
8. **Invite codes, and closed sign-ups.** Cloud Admin › Sign-ups › Invites makes a code (single or
   multi use, live 1 to 365 days, an optional plan or early-adopter grant), lists them with who
   used each, and revokes them (`invites:manage`; the list `customers:read`). While sign-ups are
   closed or early access, a live code lets its holder in at once. Sign-ups have a third rule,
   `closed`, in which only an invite makes an account; a commercial install starts with it.
   Who may sign up is one decision, `tenancy::access::Admission` (the edition, then the rule in
   force): nobody on a hub that takes no strangers, invite only, a waiting list, or open. The
   engine's refusal, the sign-in page's Sign-up tab ("Have an invite?" where only an invite works,
   opening the app's sign-up page and its code field), the app's sign-up page, the landing's
   sign-up buttons and the service card read it, so no page offers a sign-up the engine refuses
   (the gates inventory of 2026-12-22, gap 2). ADR 0027's sign-up flag is to keep the rule in
   place of the setting; it changes where the rule is kept, not who reads it.

## Why both accounts exist

The built-in account keeps the hub operable when a person's account is lost or locked: a
forgotten password with no mail set up yet, a passkey on a lost phone, a sign-in provider that
is down. Its password is the claimant's own, kept apart, and its way back is the server alone.
The master account is the person: their name, their address, their sessions, their AI apps, their
customer space; it is what Cloud Admin shows as the owner.

## Safeguards of the built-in account

- It holds the owner's whole authority (the Admin role: every permission a role can hold), so it
  can repair anything, and nothing more: it is not the owner of record.
- Every sign-in to it is recorded on the home tenant's chain (`builtin.signed_in`) and shown in
  Cloud Admin › Overview, its last sign-ins listed.
- Its password is never a default, is checked for strength, and is reset only from the server.
- MFA is offered to it as to every account (a passkey today; an authenticator app is POA&M 34).

## Consequences

- Code: `identity::accounts::{claim, builtin, signup}`, `identity::onboarding` (the typed API of
  the claim, the master account, sign-up, the built-in account's view and the propagation offer),
  `tenancy::invites`; migration 0071; `SignUp::Closed`.
- UI: `/claim` and `/signup` are the app's pages (`ui/src/routes/claim/`,
  `ui/src/routes/signup/`); `/welcome` is the profile gate; Cloud Admin › Sign-ups › Invites.
- Deploy: `install.sh` ends with the claim link and what the AI does with it; a commercial
  install starts with sign-ups closed (`DEVAGOTCHI_HUB_SIGN_UP_START=closed`, saved once when
  nothing was chosen).
- What 0066 dropped stays dropped: the recovery codes (`auth_recovery_codes`) and the panel-only
  sign-in are not restored; the command line is the built-in account's recovery.
- Not yet: an authenticator app (TOTP) for MFA (POA&M 34); sending the propagated login to Nomen;
  sign-up through a sign-in provider (Google, GitHub) carrying an invite code.
