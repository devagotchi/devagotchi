---
status: active
category: identity
type: plan
updated: 2026-12-15
---

# Sign-in and sessions to current practice

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-14: "no shortcuts whatever I need to do to have this
  properly supported we need to do it. I.E we should have the login/password/username modern
  best practice and we do the work now that makes it feel turnkey effortless experience for the
  user maximizing identity/session management and latest deps/tools used so we can maximize AI
  and session management".
- PR: one per milestone, `increment-419/sessions` first.
- Branch / baseline: `increment-419/sessions` from `increment-412/activity-route` (#418), since
  main does not build until #418 merges.
- Objective: a person signs up, signs in and stays safe the way current standards say, with no
  effort: passkeys offered first and from autofill, passwords judged by length and leaks, every
  place they are signed in visible and ended in one click, a second check before anything that
  could take the account over, and AI apps signed in as the MCP specification now says.
- Non-goals: single sign-on for organisations (SAML, SCIM); a hosted identity provider for other
  apps (ADR 0006: Nomen is the suite's); phone-number factors (SMS is not offered).
- Related: [identity](identity.md) (the Shippin ID; every app its own sign-in),
  [sessions and events](../../engine/plans/sessions-and-events.md) (E5, the sessions page: this plan builds its
  browser half first), [launch UI](../../ui/plans/launch-ui.md) (L12, usernames).

## Today (read 2026-12-14 at `150b888b`)

In place:
- Argon2id (19 MiB, t=2, p=1).
- A `__Host-` session cookie (HttpOnly, SameSite=Lax); only the token's SHA-256 is stored. 30 days idle, 90 days at most.
- A new session token at sign-in.
- PKCE with S256 only, and codes that last 120 seconds and work once.
- Refresh tokens that rotate, where a reused one ends the whole family.
- Tokens bound to their resource (RFC 8707).
- A consent screen, and connected AI apps listed and ended.
- Google and OIDC sign-in with state, nonce and PKCE.
- A magic link that is 256-bit, stored hashed, single use and 15 minutes long.

Missing or partial, by what they cost a hosted service:
1. **Where you are signed in:** a person cannot see their sessions, end one, or sign out
   everywhere else. No device or address is kept.
2. **Changing a password:** it needs no current password and leaves every other session open.
3. **A second check:** nothing is asked again before changing the email or password. There is
   no account deletion at all.
4. **Second factors:** no authenticator app (TOTP) and no recovery codes.
5. **Throttling:** it is kept in memory and per address only, so any stranger can lock a person
   out. Unknown names share one bucket, which gives away which names exist.
6. **Passwords:** the minimum is 8 characters, with no maximum and no check against leaked or
   common passwords.
7. **Passkeys:** they are not offered from autofill or after a password sign-in. A signed-in
   person cannot add, rename or remove them.
8. **Sign-up says an email already has an account.**
9. **New sign-ins:** no email about a new sign-in, and sign-ins are not recorded.
10. **AI apps:** client registration is open with no rate limit. Client ID Metadata Documents
    (MCP 2025-11-25) are missing. Device-grant tokens have no fixed end.

## Milestones and tasks

| Id | Milestone | Where | Acceptance | Status |
|---|---|---|---|---|
| S1 | **Where you are signed in**: each browser session keeps its device (from the user agent) and address (through `tenancy.trusted_proxies`). The Security page lists them, this browser first, each with when it was last used, and ends one, or every one but this. A password change ends every other session and, unless the person signed in within the last 10 minutes, needs the current password | `identity/accounts/sessions/`, `identity/sessions/` (typed endpoints), migration 0061, `apps/web/src/routes/(space)/security/` | Postgres tests: the list holds this browser and the other, marks this one, never shows another account's; ending one stops its cookie; ending the rest keeps this one; a password change without the current password is refused after 10 minutes and ends the others. UI tests and stories for every state | in progress |
| S2 | **Passwords by length and leaks** (NIST SP 800-63B-4): at least 15 characters when the password is the only factor and 8 beside a second one; at least 64 accepted; no composition rules. Every new password is checked against common and leaked passwords, against a list shipped with the hub, and, where the operator leaves it on, against Have I Been Pwned's k-anonymity range (five hex digits of a SHA-1 leave the hub) | `identity/accounts/passwords/`, `config/live` | refused: a 14-character only factor, a listed password, a leaked one (mocked range); kept: a 64-character passphrase | next |
| S3 | **Throttling in Postgres** that cannot lock a person out: failures counted per address and per account-and-address, slowing down step by step; a correct password from a new address still works; unknown names no longer share a bucket | `identity/accounts/passwords/`, migration | Postgres tests across two hub instances; a stranger's failures do not lock the owner out | next |
| S4 | **A second check** before changing the email, the password or a passkey, ending sessions or deleting the account: a passkey, or the password, unless the person signed in within 10 minutes. **Delete my account** with a 7-day grace period and an email | `identity/`, Security page | each sensitive change refused without a fresh check; deletion ends sessions at once and removes the data after the grace period | next |
| S5 | **Passkeys first**: offered from the browser's autofill (`mediation: "conditional"`, `autocomplete="username webauthn"`); created automatically after a password sign-in where the browser supports it (conditional create); added, renamed and removed from the Security page; an unknown credential answers 404 so the browser forgets it (Signal API) | `identity/web/passkeys.rs`, `web/assets/passkey.js`, Security page | browser tests with a virtual authenticator for each | next |
| S6 | **Second factors**: an authenticator app (TOTP, RFC 6238) and ten single-use recovery codes, required for the hub's operators and staff | `identity/accounts/`, Security page | codes accepted once inside their window; recovery codes work once; staff without a second factor are sent to set one up | next |
| S7 | **New sign-in notices**: each sign-in from a device not seen before writes `account.signed_in` to the activity stream and sends an email ("New sign-in: Chrome on Windows, near …") with a link to end it | `events/`, `notify/` | a new device emails once; the same device does not | next |
| S8 | **No account enumeration**: sign-up with a taken email shows the same "check your email" page and emails the owner instead | `identity/web/sign_in.rs` | the two answers are byte-identical | next |
| S9 | **AI apps as MCP 2025-11-25 says**: Client ID Metadata Documents (`client_id` an https URL, fetched and cached under limits), the metadata advertising them, dynamic registration rate-limited per address, and device-grant families ended at a fixed length | `identity/web/oauth.rs`, `identity/accounts/oauth/` | a CIMD client completes the flow; a registration flood is refused; device tokens end | next |
| S10 | **Current dependencies**: the Dependabot updates (#412 to #417) merged once main builds, and each identity crate at its latest release | `Cargo.toml`, `apps/web/package.json` | `cargo update` and `npm outdated` show nothing behind for identity | next |

## Validation

Each milestone runs its focused tests against Postgres with `DEVAGOTCHI_TEST_REQUIRE_POSTGRES=1`
(nothing skips), then CI; merged only on green. Browser flows use Playwright with a virtual
authenticator.

## Risks

- **A longer minimum turns people away at sign-up.** Passkeys are offered first, and the
  password field says what it needs as it is typed.
- **Have I Been Pwned is an outside service.** It is off when the operator turns it off. The
  shipped list still applies, and a timeout never blocks a sign-up.
- **Keeping addresses is personal data.** It is kept only with the session, deleted with it,
  and named on the privacy page.

## Sources

- [NIST SP 800-63B-4, passwords](https://pages.nist.gov/800-63-4/sp800-63b/passwords).
- [NIST SP 800-63B-4, sessions](https://pages.nist.gov/800-63-4/sp800-63b/session).
- [OWASP Session Management Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html).
- [Passkey form autofill (web.dev)](https://web.dev/articles/passkey-form-autofill).
- [Conditional create (Chrome)](https://developer.chrome.com/docs/identity/webauthn-conditional-create).
- [MCP authorization, 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization).
- [OAuth security best current practice](https://www.ietf.org/archive/id/draft-ietf-oauth-security-topics-19.html).

## Delivery

**DELIVERY INCOMPLETE: S1 in progress.**
