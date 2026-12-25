---
status: accepted
categories: [identity, commercial, deployment, ui, product]
decides: The built-in account returns beside the person's own master account, with a one-hour single-use claim link and invite codes, and a commercial install starts with sign-ups closed; amended 2026-12-23, the claim page mails a fresh link to the owner address the install names; amended 2026-12-25, the claim makes the operator's sign-in, asks no customer field and lands in Cloud Admin.
date: 2026-12-22
amended: 2026-12-25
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
- UI: `/claim` and `/signup` are the app's pages (`apps/web/src/routes/(access)/claim/`,
  `apps/web/src/routes/(access)/signup/`); `/welcome` is the profile gate; Cloud Admin › Sign-ups › Invites.
- Deploy: `install.sh` ends with the claim link and what the AI does with it; a commercial
  install starts with sign-ups closed (`DEVAGOTCHI_HUB_SIGN_UP_START=closed`, saved once when
  nothing was chosen).
- What 0066 dropped stays dropped: the recovery codes (`auth_recovery_codes`) and the panel-only
  sign-in are not restored; the command line is the built-in account's recovery.
- Not yet: an authenticator app (TOTP) for MFA (POA&M 34); sending the propagated login to Nomen;
  sign-up through a sign-in provider (Google, GitHub) carrying an invite code.

## Amendment, 2026-12-23: a fresh claim link by email, never a shell

### The problem

Point 3 left the operator a terminal as the only way to a fresh link: the claim link lives one hour,
and once it lapses only the hub's log and `devagotchi hub claim-link --new` on the server hand out
another, so an owner whose link expired, or who has the hub's address and no link at all, needs SSH.
The operator, 2026-12-23: "WHAT THE FUCK DID I SAY ABOUT FUCKING UI AND PROCESSES TO PROPERLY GROUNDED
IN REAL WORLD FUCKING EVIDENCE GETS THIS THE FUCK DONE". The owner must never need a terminal or SSH
to take over their own hub.

### What established products do (each read 2026-12-23, from the product's own pages or code)

- **Discourse** asks for the admins' addresses at install, and mails only them.
  [`samples/standalone.yml`](https://github.com/discourse/discourse_docker/blob/main/samples/standalone.yml):
  `DISCOURSE_DEVELOPER_EMAILS`, "List of comma delimited emails that will be made admin and developer
  on initial signup", and the mail server "used for validation of new accounts".
  [INSTALL-cloud.md](https://github.com/discourse/discourse/blob/main/docs/INSTALL-cloud.md): the
  installer asks "Admin email(s)", and "Make sure you register with one of the admin emails you
  entered during installation to get admin privileges."
  [`FinishInstallationController`](https://github.com/discourse/discourse/blob/main/app/controllers/finish_installation_controller.rb):
  `register` refuses any address not on that list (`raise Discourse::InvalidParameters.new if
  @allowed_emails.exclude?(email)`), sends the activation email, `resend_email` sends it again, and
  `ensure_no_admins` refuses every step once an admin exists. That controller has no rate limit of
  its own.
- **GitLab** takes the first administrator's address and password at install, or makes a random
  password kept on the server for a day.
  [Linux package install](https://docs.gitlab.com/install/package/ubuntu/): `GITLAB_ROOT_EMAIL`
  "Custom email for the root administrator account", `GITLAB_ROOT_PASSWORD`, "These variables only
  work during the first installation"; otherwise it "stores the password in
  `/etc/gitlab/initial_root_password`", which "stays on the server until the first `gitlab-ctl
  reconfigure` run after 24 hours deletes the file".
  [Docker](https://docs.gitlab.com/install/docker/installation/): read with `docker exec -it gitlab
  grep 'Password:' /etc/gitlab/initial_root_password`, "automatically deleted in the first container
  restart after 24 hours". [Reset](https://docs.gitlab.com/security/reset_user_password/): on the
  server, `gitlab-rake "gitlab:password:reset"`.
- **Grafana** names its first admin in its config.
  [Configuration, `[security]`](https://grafana.com/docs/grafana/latest/setup-grafana/configure-grafana/):
  `admin_password`, "Set once on first-run. Default is `admin`"; `admin_email`, "The email of the
  default Grafana Admin, created on startup. Default is `admin@localhost`."
- **Plex** ties a new server to the owner's account at its own service.
  [`plexinc/pms-docker`](https://github.com/plexinc/pms-docker/blob/master/README.md): `PLEX_CLAIM`,
  "The claim token for the server to obtain a real server token. If not provided, server will not be
  automatically logged in", obtained "to login your server to your plex account by visiting
  https://www.plex.tv/claim". plex.tv/claim itself refused an automated read (403), so the token's
  lifetime is not taken from Plex here.
- **Coolify** warns against a first-visitor window and offers the address at install instead.
  [Installation](https://coolify.io/docs/get-started/installation): "Create your admin account as soon
  as installation finishes", because "Anyone who reaches the registration page first can become the
  instance admin and gain root access to your server"; with `ROOT_USER_EMAIL` and
  `ROOT_USER_PASSWORD` set "Coolify creates the root account only from these values" and
  "registration in the browser stays closed".
- **Portainer** closed its first-visitor window with a token in the server's log.
  [Install](https://docs.portainer.io/start/install-ce/server/docker/linux): "By default, new
  Portainer instances require a setup token to complete first-time setup";
  [Initial setup](https://docs.portainer.io/start/install-ce/server/setup): "Your setup token can be
  found in your Portainer server logs - look for the `setup_token=` line." Neither page says today
  how long the first-run window stays open, so the five minutes `claim/mod.rs` once cited are not
  claimed here.

What they agree on: the first administrator's address is given at install (Discourse, GitLab,
Grafana, Coolify) or the server is bound to the owner's account elsewhere (Plex); an open
first-visitor window is what their own docs warn against (Coolify) or replaced (Portainer, with a
token in the log, as this hub's claim link is). Only Discourse mails anything to take over a new
install, and only to the addresses the install gave, again on request, and never once an admin
exists.

### Considered options

1. **A link mailed to an address typed on the claim page.** Refused: whoever reaches the page
   first would claim the hub, Coolify's warning.
2. **A first-visitor window with a timeout** (Portainer's older form, Coolify's open registration).
   Refused, as both products now steer away from it.
3. **A longer-lived link** (GitLab's day-long password file). Refused: it still takes the server to
   read, and widens the time the pasted link works for whoever else saw it.
4. **The owner's address named at install, and a fresh link mailed only to it on request from the
   claim page** (Discourse's form, with the address GitLab, Grafana and Coolify take at install).
   Chosen.
5. **A claim token from the owner's account at the service** (Plex). For the hosted edition this is
   option 4's address: the control plane that orders a hub knows its customer's verified address and
   passes it as the owner's. A token handed between the control plane and the hub is not built.
6. **Each mailed link in place of the live one** (as `claim-link --new` does). Refused: a stranger who
   reaches `/claim` could end the link the AI pasted to the owner, again and again within the limits,
   a denial of service on the very handover this protects. A mailed link is added beside the live
   ones instead (point 11).

### Decision

9. **The install names its owner's address.** `install.sh --owner-email ADDRESS` writes
   `DEVAGOTCHI_HUB_OWNER_EMAIL` to `.env`; a re-run that omits it keeps it, `--owner-email none` clears
   it, and `update.sh` keeps it (it edits only its own lines); `compose.yaml` hands it to the hub. It
   pins the live setting `identity.owner_email` (Cloud Admin › Settings › Service, "The owner's
   address", which shows it and leaves it); without it the setting is set there. `deploy/setup.json`
   asks it (`owner_email`, class `ask`). A hub installed before this gets it once: the runbook's AI runs
   the install again with `--owner-email` (a re-run keeps everything else), or, once claimed, Cloud
   Admin sets it. A hosted hub's control plane passes its customer's verified address.
10. **The mail account the install uses:** the catalog's SMTP entry, connected on the server at
    install as the DNS provider is (`devagotchi hub providers connect smtp`, its credentials typed at
    the prompts, then a restart that puts it in force; the claim link survives the restart), or the
    install's own `--email-from`. Point 3's link and words are unchanged: the installing AI still
    pastes the link to the person at once.
11. **The claim page offers "Email me a fresh claim link"** while the hub is open to a claim, and only
    when it has an owner address and mail (`ClaimAnswer::mail`, which says which is missing and never
    the address). `identity_claim_mail` makes a new one-hour code and **adds** it beside the live
    ones, never in place of them, so a stranger who reaches `/claim` cannot end the link the
    installing AI pasted to the owner. Each live code keeps its own hour; at most three are live at
    once, the server's own among them (`LIVE_MAX`), and an ask past that is refused, saying a link is
    already on its way (`already_sent`); claiming with any one of them spends them all. The newest is
    kept in the state directory, so `claim-link` and a restart print it; `claim-link --new` on the
    server stays the operator's way to revoke them all and start over. The code is mailed to the owner
    address only: the request names no address and any it carries is ignored. The answer is the same
    whoever asks: if this hub has an owner address, a link is on its way. Beside the live cap, at most
    3 an hour on the asking of one client address and 6 an hour in all (`MAILS_PER_ADDRESS`,
    `MAILS_PER_HUB`), counted from the home tenant's chain, where each is `account.claim_mailed` with
    a keyed tag of the address, never the address; the hub's audit has `account.claim_code` via
    `email`. Refused once the hub is claimed, and on a hub whose config names its owner. A refused
    send says so (`mail_failed`), never a success-shaped answer.
12. **Without an owner address or mail the page says what it needs**, in plain words (the install's
    owner address, a mail account), with what whoever runs the server does one step away. No button is
    drawn that cannot work.

### Consequences of the amendment

- Code: `identity::accounts::claim::service` (`mail_claim_code`, the live cap and the limits), `identity::onboarding::
  claim_mail` (`identity_claim_mail`), `ClaimAnswer::mail`, `config::live` (`identity.owner_email`,
  the card "The owner's address"), `HubSignIn::keeping_claim_in`.
- UI: the claim page's second card (`apps/web/src/routes/(access)/claim/`), its stories for each state.
- Deploy: `install.sh --owner-email`, `compose.yaml`, `deploy/SETUP.md` and `setup.json`
  (`owner_email`, `mail_account`, step `mail_provider`).
- Tests: the Rust rules (only the owner address, the pasted link still working after a stranger
  asks, each code its own hour, three live then `already_sent`, claiming with one spends them all,
  `claim-link --new` revokes them, the hourly limits, refused once claimed, the chain row), the
  endpoint over HTTP, `tests/claim_browser.py` (the pasted link left to expire, a fresh one asked on
  the page and read from a stand-in mail server, a second one beside it, the hub claimed with the
  first and the second spent), the runbook test and `tests/deploy_scripts.sh`.
- Accepted risk: anyone who reaches the claim page can have up to three links mailed to the owner in
  an hour; each is a link only the owner's mailbox holds, none ends another, and the live cap and the
  hourly limits bound how many. The mail account's provider sees the link, as it sees a
  password-reset link.

## Amendment, 2026-12-25: the claim makes the operator's sign-in, not a customer's

### The problem

Point 2 made the master account with every field point 5 asks of an account, an age attestation
included, and the master account took the owner's username as its space's address (ADR 0027's
`address.kinds`, given at once by `make_master` and again at a start). On 2026-12-25 the operator
claimed devagotchi.com and was walked through what read as a customer's sign-up, then landed on the
public site's address. The operator, that day: the ops side asks no customer field such as age, which
belongs to the customer's side; Cloud Admin is where they run the service, and they provision accounts,
their own customer space included, the way they choose, by invite or directly. The plan they approved
that day (phase 1, item 1) set what follows.

### What established products do

The first administrator of Discourse, GitLab and Grafana (each cited, with its pages, in the
amendment of 2026-12-23 above) gives an address, a username and a password, and no age or customer
field; each lands in the product's admin area.

### Decision

1. **The claim's second step asks what staff need, and no customer field:** a username and an
   email, both signing in with the password; a first and a last name; the password.
   `identity_master_make` takes `OperatorIn`; a request that sends an age is refused
   (`invalid_request`), and the endpoint declares no `too_young`.
2. **The owner keeps no age attestation, and the profile gate asks the owner none**
   (`Accounts::missing`). Point 5 stands for customers: every customer attests their age, 18 or
   older, or 16 on a free plan. Its words "the master account and staff are held to 18" no longer
   hold for the master account; staff given a role keep what they attested as customers.
3. **The owner is given no username address**, at the claim or at any start. A space of theirs as a
   customer, with its friendly address, comes from an invite they send themselves (POA&M 316, 322),
   like any customer's.
4. **The claim lands in Cloud Admin's setup guide** (`CLAIMED_PATH`, `/cloud/overview/setup`), never a
   customer's dashboard.
5. **Which fields each kind of account asks becomes the operator's setting** in Cloud Admin (POA&M
   325, the next part of the same plan), with point 5's rule as the customer's default.

### Confirmation

`identity::onboarding::tests::claim` (no age asked, a sent age refused, the landing),
`identity::accounts::signup::tests` (the owner made with no attestation, nothing missing),
`tenancy::hosts::tests::addresses` (no username address at the claim or at a start),
`tenancy::invites::address::tests::accept` (the owner invited as a customer takes the invite's
address), the claim page's unit tests and stories, and `tests/claim_browser.py` and
`tests/m1_journey_browser.py` in a browser.
