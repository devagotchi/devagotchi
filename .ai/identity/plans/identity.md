---
status: active
category: identity
type: plan
updated: 2026-12-22
---

# Identity: one Shippin ID for every app, and every app its own sign-in

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: operator, 2026-12-07 ("take Adobe … you access via IdP all of them";
  "devagotchi by itself as every github app"; Postgres, an internal UI for debugging, identity
  for AI)
- PR: not_created
- Branch / baseline: `increment-360/identity-adr` from main `97200a14`
- Objective: build [ADR 0006](../decisions/0006-one-shippin-id-every-app-its-own-sign-in.md)
  in Devagotchi, the first app of the suite: three sign-in postures from one identity module
  (standalone, joined, Shippin-managed), activation from Nomen, AI identities as identities,
  Postgres configured for production, and an identity console for operating and debugging.
- Non-goals:
  - an identity provider inside Devagotchi (Nomen is the only one);
  - Nomen's own work (listed as N1 to N3, built in `nomen-v1`);
  - billing;
  - other apps' builds (they follow the same pattern in their own repositories).
- Canonical architecture / related plan:
  - [ADR 0006](../decisions/0006-one-shippin-id-every-app-its-own-sign-in.md);
  - [the identity pattern](../patterns/identity-and-config.md);
  - [free edition](../../product/archive/free-edition.md) D1, D1a, D1b and S0;
  - [cloud edition](../../commercial/plans/cloud-edition.md), whose decision 4 and C14 this replaces;
  - D25 in [the product plan](../../product/archive/product-and-platform-plan.md) §14.

## The model, in one table

| Adobe | The suite |
|---|---|
| One Adobe ID for every app | One Shippin ID, issued by Nomen |
| Photoshop, After Effects: each signs in on its own, with the same ID | Devagotchi, Vaultix, WardenClyffe, Clyffy: each its own sign-in, with "Continue with Shippin" |
| Signed in once, every app knows you | Every app is an OpenID Connect client of Nomen |
| The plan decides which apps you have | The Shippin ID's activated apps (Nomen's claim); an app not activated shows "Activate" |
| The Creative Cloud app | The shippin.ai panel |
| (none: Adobe has no self-hosting) | Standalone and joined postures: self-hosted from GitHub with the app's own accounts |

## Milestones and tasks

| Task | What | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| I1 | The decision: ADR 0006 and this plan; the cloud plan's decision 4 and C14 marked superseded; the editions name the identity boundary; the identity pattern gains postures, activation and AI identities | operator's acceptance | this PR, merged | in review |
| I2 | **The posture setting** on `/admin` → Sign-in: standalone, joined or Shippin-managed. Managed turns off the app's own sign-up, password, email link and other providers for everyone but the owner, who keeps one passkey for when Nomen is unreachable | I1, I3 | hub tests: a managed hub refuses a password sign-in and a sign-up, offers only "Continue with Shippin", and lets the owner in by passkey with Nomen stopped; switching back to standalone restores every method | not started |
| I3 | **The ID token's checks** (free edition D1b, unchanged): `azp`, `iat`, the discovery endpoints on the issuer's own origin, no redirects on discovery and keys | I1 | the D1b tests, as written there | not started |
| I4 | **Activation:** in the managed posture, a Shippin sign-in is let in only when the app's id is in the activated-apps claim; otherwise an "Activate Devagotchi" page with one button to Shippin's activation address (a setting) and back | I2, N2 | hub tests against a stand-in issuer: an activated ID signs in; one without the claim sees the Activate page and no session; after activation, the same sign-in goes through | not started |
| I5 | **Client ID Metadata Documents in the hub's own OAuth server** (D25's design): an AI client whose `client_id` is an https URL is fetched (https only, no redirects, private addresses refused, size and time caps, cached) and treated as a public client with PKCE | I1 | hub tests with a fake client document: Claude's and ChatGPT's shapes accepted; a redirect not in the document, a private address and an oversized document refused | not started |
| I6 | **Postgres for production:** the pool's size and its acquire, statement and idle-in-transaction timeouts from `storage` (defaults stated, `/admin` shows them); one sweep of expired sessions, codes, links and device codes with counts in the log and the console; a test that the session, token and linked-identity lookups use their indexes | I1 | store tests: a statement past the timeout fails with a clear error; the sweep removes only expired rows and reports the count; `EXPLAIN` of each hot lookup shows an index scan | not started |
| I7 | **The identity console** (`/admin` → Identity): sign-in methods and their health, Nomen's reachability, activity over time, people and AI with last use and revoke, a sign-in trace kept a day with every secret removed, store health | I2, I6 | hub tests: a failing provider shows its last error; a refused sign-in's trace shows the check that refused it and no token; revoking from the console ends that session; no page shows a secret (a test scans every console page for the test secrets) | not started |
| I8 | **AI identities:** every call recorded with the person, the agent or AI app, and the machine; an AI stops when its person is disabled; "end all AI access" on the person's own page ends their AI connections, agents' credentials and API keys at once | I1 | hub tests: a disabled person's agent and AI token are refused on the next call; the one action leaves no live AI credential; the audit row names all three | not started |
| I9 | **devagotchi.com in the managed posture**, end to end (replaces C14) | I2, I3, I4, N1, N2, open question 1 | the operator signs in on his phone with his Shippin ID, is asked to activate Devagotchi once, connects Claude, and runs a tool on a machine | not started |

**Nomen's side** (built in `nomen-v1`; Devagotchi waits on them):

| Task | What | Needed by |
|---|---|---|
| N1 | Client ID Metadata Documents (Nomen's M5), so a self-hosted app joins with nothing registered (free edition S0) | joined posture with no registration; I9 |
| N2 | The activated-apps claim in the ID token and `userinfo`, and the activation page that provisions an app and returns | I4, I9 |
| N3 | A person's AI access across apps in the panel (Nomen's agent apps, `act` chains) | the cross-app view in ADR 0006, point 5 |

## Risks and approved decisions

- Approved by the operator, 2026-12-07: the Adobe model and the scope (Postgres, an internal UI
  for debugging, identity for AI). The ADR is proposed until he accepts it.
- Open: devagotchi.com's first connect versus Shippin-only sign-in (ADR 0006, open question 1).
  It blocks I9 only.
- Recovered 2026-12-22, the operator's own statements:
  - **Linking a sign-in method later**, 2026-12-22: "the google auth that will use the same one
    that is for shippin so we can truly offer that vibe experience where they can easily access
    all of our products and if they choose username and password first and then google auth later
    it just offers to link them". So a person who signed up with a username and password and
    later signs in with Google is offered to link the two, never given a second account.
    - **Recommended:** linking needs the person signed in to the first account, or proven by
      that account's own verified email. A matching email address alone never joins two
      accounts, because joining on email alone is how account pre-hijacking works (an account
      made in someone's name before they arrive, then merged into theirs).
    - "The same one that is for shippin" is read in [the playback](../../product/plans/vision-playback.md)
      D6: one Google Cloud project and consent screen, with Devagotchi's own OAuth client.
    - It goes with POA&M 87's master account (username and email both required).
  - **Nomen's sign-in address**, 2026-11-15: "Nomen is the product but the auth will be our
    auth.shippin.ai that has google auth app and github oauth app". The address is Nomen's to
    deploy (N1 to N3). In Devagotchi it is only ever a setting, the issuer a hub is given, never a
    default (ADR 0007 decision 3).
- The managed posture's owner passkey is a way in that does not go through Nomen. That is
  deliberate (Nomen down must not lock the owner out), and it is the owner's alone.
- Behaviour on existing hubs: nothing changes until an owner picks another posture. Every hub
  today is standalone or joined.
- C14's unpushed branch (`increment-360/central-sign-in`) is discarded. C13 (#359) is unaffected.

## Verification receipts

I1 is documents only. The dry run in ADR 0006 was made against main `97200a14` by reading the
named files on 2026-12-07; no tests were run for it.

## Delivery

Implementation: I1 written, I2 to I9 not started. Validation: none run (documents only).
Push: not_verified. PR: not_created. Main: not_verified.
**DELIVERY INCOMPLETE: NOT PUSHED / NOT MERGED TO MAIN**
