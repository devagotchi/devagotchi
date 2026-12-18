# AI-operated deployment: any AI, pointed at the repository, sets up the server with its operator

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Request: the operator, 2026-12-18: "I need to be able to go to a random AI point to my private repo
  which is suppose to either be the full solo/commercial version or it is pulling both the public
  repo and then the private … the claim code is an accepted mitigation where the claim can be exposed
  to AI because we are going to have it immediately replaced by the operator setting the credentials
  … the operator will see the built in account and set the password, and the recovery codes that they
  can download … machine code tailored so AI can trigger … made clear to AI to not make assumptions
  but to get direct input for specific fields such as the domain … grounded in facts and research".
- Reconciles: [commercial-launch.md](commercial-launch.md) 1.5, 1.7, 1.8, 8.4;
  [platform-foundations.md](platform-foundations.md) P5; the input domain
  (`engine/hub/src/input`, agenticff-factory-flow.md F4). Each keeps its rows; this plan owns the
  path from "an AI was given the repository" to "the operator runs the service".

## What the research says (read 2026-12-18)

- **An AI asks a person for input through MCP elicitation.** Form mode collects structured,
  non-sensitive fields through the AI client; URL mode (MCP 2025-11-25, SEP-1036, final) sends the
  person to a page outside the client for anything sensitive, so it never passes through the AI.
  The later text of the specification forbids form mode for passwords, API keys, tokens and payment
  details. ([elicitation, 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25/client/elicitation),
  [SEP-1036](https://modelcontextprotocol.io/seps/1036-url-mode-elicitation-for-secure-out-of-band-intera),
  [latest](https://modelcontextprotocol.io/specification/latest/client/elicitation))
- **Recovery codes are NIST "look-up secrets"** (SP 800-63B-4, final July 2025): issued by the
  verifier over an authenticated, secure channel (never by email), each used once, protected by the
  verifier (stored as hashes). ([SP 800-63B-4](https://pages.nist.gov/800-63-4/sp800-63b/authenticators))
- **Repositories that AIs set up carry instructions written for agents** (`AGENTS.md`, a `SETUP.md`
  "if a human sends you this repo and says set this up"); a deploy section stops an agent from
  improvising. No standard covers how such a file asks the operator for input: MCP elicitation is
  the standard for that, and a machine-readable list of steps is how a file can say it.
  ([DeployHQ on deploy sections](https://www.deployhq.com/blog/claude-md-agents-md-examples))
- **What exists here:** the hub's MCP speaks protocol 2025-06-18 (form-mode elicitation only, and
  the hub does not use it); the input domain already does URL mode by hand: an action answers
  `needs_input` with a link to the hub's own page, the person answers there, and a secret goes from
  that page to the sealed store. The installer (`deploy/compose/install.sh`) takes the domain and
  prints the claim link; the commercial repository (`devagotchi/devagotchi-cloud`) carries core as
  its `core` submodule, so one clone with submodules is the whole commercial product.

## Decisions

| | Decision | Why |
|---|---|---|
| A1 | **One runbook for agents, one machine-readable list of steps.** `deploy/SETUP.md` (prose an AI reads first) and `deploy/setup.json` (each step: what it runs, each input it needs and its class, what it produces). The commercial repository's `AGENTS.md` sends an AI to `core/deploy/SETUP.md` with the commercial image; the core's `AGENTS.md` does the same for the self-hosted one. | Any AI, any client: the steps are data, so none is improvised |
| A2 | **Every input has a class, and the class decides how it is asked.** `ask`: the operator states it in the conversation (the domain, their email, the server's address and user, the edition); the AI never infers, guesses or reuses one from elsewhere. `page`: a secret, typed only by the operator on their own page or in their own terminal (the built-in account's password, a provider's token, the image registry token); never in the conversation. `shown-once`: made by the server and shown to the operator once (recovery codes). `derived`: worked out from inputs (the DNS records from the domain and the address) and shown to the operator before it is used. `exposed`: may pass through the AI by design (the claim link, A3). | MCP's rule (form mode for the ordinary, URL mode for secrets), applied before the hub exists |
| A3 | **The claim link may pass through the AI: an accepted, bounded risk.** It is single-use, lives 24 hours (`auth.tokens.claim_secs`), only its hash is kept, it is on the audit chain, and it is spent within minutes: the operator's first step on it sets the built-in account's password and makes their own account, after which no claim is possible. Whoever holds it can do no more than the operator is about to do, and only until then. | The AI that ran the installer must be able to hand over the first page; a hidden log is not more secure |
| A4 | **The claim is two credentials and a way back.** The built-in account's password (the operator types it, `page`), ten recovery codes for it (`shown-once`: at least 64 random bits each, stored as hashes, each used once, rate-limited, downloadable as a file, never shown again; a new set voids the old), then the operator's own account. The built-in account signs in only on the operations panel's address. | NIST's look-up secrets; GitHub and Google issue recovery codes the same way |
| A5 | **The hub speaks MCP 2025-11-25 and asks through elicitation where the client can.** `needs_input` becomes a URL-mode elicitation for a secret and a form-mode one for an ordinary field when the client declares the capability; the link stays for clients that do not. | The AI client shows the request natively; nothing secret reaches the model |
| A6 | **No step needs the operator's terminal except two:** making the server (their cloud account) and logging the server into the image registry with their token. Everything else is the AI over SSH, or the operator on their own page. | Turnkey for a person and for an AI alike |

## Checklist

| Id | Item | Done when | Status |
|---|---|---|---|
| S1 | `deploy/SETUP.md` and `deploy/setup.json` (A1, A2), held to the installer by a test | an AI given only the repository asks for exactly the `ask` inputs and nothing else | written 2026-12-18 |
| S2 | The commercial repository's `AGENTS.md` and README send an AI to `core/deploy/SETUP.md` with `--track ghcr.io/devagotchi/devagotchi-cloud:main` | an AI given only the commercial repository reaches S1 | built 2026-12-18 (devagotchi-cloud 4797219 `AGENTS.md`; core's `AGENTS.md` points at the runbook too) |
| S3 | Postgres 19 in the stack: `compose.yaml` still defaults to `postgres:18` (found 2026-12-17); pinned by digest, with the upgrade of an 18 volume (commercial-launch 2.1) | a fresh install runs 19; an 18 install upgrades | new stacks: built 2026-12-18 (install.sh writes 19 by digest; a stack installed before keeps 18, written down, so an update cannot change the major under its data; `tests/install_env_keep.sh`); the 18 upgrade: to do |
| S4 | The claim's built-in account, signed in only on the panel (commercial-launch 1.7; commit 7498cbe9) | on main and on a fresh server | built, not on main |
| S5 | Recovery codes for the built-in account (A4) | tests: shown once, each used once, hashed, rate-limited, a new set voids the old | built 2026-12-18 (`identity/accounts/recovery`, migration 0065; the claim page shows them once with Download and Copy; `/auth/recovery`, panel-only for the built-in account) |
| S6 | The installer prints the claim link as a line an AI can read (`claim_url=…`), beside the person's words | S1's runbook hands it over without parsing prose | built 2026-12-18 (`claim_url=<link>`, held to the runbook by its test) |
| S7 | MCP 2025-11-25 and elicitation (A5) | Claude Code shows a provider token request as a URL elicitation; the model never sees the token | to do |
| S8 | A server with no domain yet: the operations panel on its address (commercial-launch 1.7, the installer half) | S1 works when the operator has no domain | to do |
| S9 | DNS through the provider catalog: after the operator names the domain, its nameservers name the provider; the operator connects its token on the Providers page; the hub writes the records (platform-foundations P5, Cloudflare first) | the five hosts resolve without the operator editing DNS by hand | catalog built; adapter to do |
| S10 | The commercial image for arm64 as well as x86_64 | an arm64 server installs it | to do |
| S11 | End to end: a fresh server, an AI given only the commercial repository, the operator answering only what S1 asks | recorded once, every rough edge a row here | to do |
