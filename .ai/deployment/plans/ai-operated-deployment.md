---
status: active
category: deployment
type: plan
updated: 2026-12-24
---

# AI-operated deployment: any AI, pointed at the repository, sets up the server with its operator

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Request: the operator, 2026-12-18: "I need to be able to go to a random AI point to my private repo
  which is suppose to either be the full solo/commercial version or it is pulling both the public
  repo and then the private … the claim code is an accepted mitigation where the claim can be exposed
  to AI because we are going to have it immediately replaced by the operator setting the credentials
  … the operator will see the built in account and set the password, and the recovery codes that they
  can download … machine code tailored so AI can trigger … made clear to AI to not make assumptions
  but to get direct input for specific fields such as the domain … grounded in facts and research".
- Reconciles: [commercial-launch.md](../../product/plans/commercial-launch.md) 1.5, 1.7, 1.8, 8.4;
  [platform-foundations.md](../../ops/plans/platform-foundations.md) P5; the input domain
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

## First run, as others do it (read 2026-12-19)

The operator, 2026-12-19: "CLAIMING A fresh instance needs to be faithfully authored grounded in
real world modern examples … i think the built in password is pointless". Read from each product's
own documentation that day:

| Product | First address | What keeps a stranger out | Default account | Source |
|---|---|---|---|---|
| Portainer CE | `https://<IP>:9443`, its own self-signed certificate | a `setup_token=` line in the server's log | none: the first user, made on the setup page, is the admin | docs.portainer.io/start/install-ce/server/setup |
| Jenkins | `:8080` | the initial admin password, in the log and a file on the server | none: "Create First Admin User" after unlocking | jenkins.io/doc/book/installing/docker |
| Coolify | `http://<IP>:8000` | a 10-minute window after start ("Anyone who reaches the registration page first can become the instance admin") | none: the first person registers; or `ROOT_USER_EMAIL` and `ROOT_USER_PASSWORD` at install | coolify.io/docs/start-with-self-hosted |
| Home Assistant | `:8123` | nothing stated | none: "Create owner account", then the rest of onboarding | home-assistant.io/getting-started/onboarding |
| GitLab, Grafana | their domain or `:3000` | not stated | yes: `root` with a generated password, `admin`/`admin`; both let you set or disable it | docs.gitlab.com/install/docker; grafana.com configure-grafana |

The current pattern is the first four: a one-time code that only the person with the server has,
then the person makes their own owner account, then onboarding. A built-in default account is the
older pattern, and both products that keep it let you replace it at install. Let's Encrypt issues
certificates for bare IP addresses since 2026-01-15 (`shortlived` profile, about six days, HTTP or
TLS challenge only: letsencrypt.org/2026/01/15/6day-and-ip-general-availability); Caddy's automatic
HTTPS gives an IP address its own self-signed certificate (caddyserver.com/docs/automatic-https).

How a Devagotchi server is claimed, therefore:

1. **The install prints the setup link** (`claim_url=`, S6): the server's address and a one-time
   code, 24 hours, only its hash kept; also in the hub's log, and `devagotchi hub claim-link` on the
   server prints a new one. This is Portainer's `setup_token` and Jenkins' initial password.
2. **The claim page makes the owner's own account**: the code (filled in from the link), a name,
   then a passkey or an email and password. On an IP address the page offers the password alone:
   a browser makes no passkey for an IP. Whoever claims a hosted hub runs the service (Cloud
   Admin). **There is no built-in or default account** (A4, replaced).
3. **Operators named at install do not close the claim.** An `email:` operator counts only once
   that address is verified, which needs email delivery a fresh server does not have; closing the
   claim on it left a new server that nobody could run. Only an owner fixed in the config closes it.
4. **Lost access** is recovered on the server, as GitLab's and Grafana's command line do it:
   `devagotchi hub owner` prints a one-time link that gives the owner a new sign-in.
5. **Then onboarding** (S12): the domain, email delivery and sign-in methods, each skippable and
   each on Cloud Admin → Settings afterwards.
6. **A server with no domain yet** (S8) answers at `https://<IP>:<port>`: Caddy's self-signed
   certificate first, as Portainer does, with its fingerprint printed by the installer so the
   warning can be checked; a Let's Encrypt IP certificate where Caddy can ask for one.

## Decisions

| | Decision | Why |
|---|---|---|
| A1 | **One runbook for agents, one machine-readable list of steps.** `deploy/SETUP.md` (prose an AI reads first) and `deploy/setup.json` (each step: what it runs, each input it needs and its class, what it produces). The commercial repository's `AGENTS.md` sends an AI to `core/deploy/SETUP.md` with the commercial image; the core's `AGENTS.md` does the same for the self-hosted one. | Any AI, any client: the steps are data, so none is improvised |
| A2 | **Every input has a class, and the class decides how it is asked.** `ask`: the operator states it in the conversation (the domain, their email, the server's address and user, the edition); the AI never infers, guesses or reuses one from elsewhere. `page`: a secret, typed only by the operator on their own page or in their own terminal (the built-in account's password, a provider's token, the image registry token); never in the conversation. `shown-once`: made by the server and shown to the operator once (recovery codes). `derived`: worked out from inputs (the DNS records from the domain and the address) and shown to the operator before it is used. `exposed`: may pass through the AI by design (the claim link, A3). | MCP's rule (form mode for the ordinary, URL mode for secrets), applied before the hub exists |
| A3 | **The claim link may pass through the AI: an accepted, bounded risk.** It is single-use, lives 24 hours (`auth.tokens.claim_secs`), only its hash is kept, it is on the audit chain, and it is spent within minutes: the operator's first step on it sets the built-in account's password and makes their own account, after which no claim is possible. Whoever holds it can do no more than the operator is about to do, and only until then. | The AI that ran the installer must be able to hand over the first page; a hidden log is not more secure |
| A4 | **Replaced 2026-12-19** by "First run, as others do it": the claim makes the owner's own account; there is no built-in account and no recovery codes (migration 0066 switches off any built-in account a claim made). The way back is `devagotchi hub owner` on the server. |
| A5 | **The hub speaks MCP 2025-11-25 and asks through elicitation where the client can.** `needs_input` becomes a URL-mode elicitation for a secret and a form-mode one for an ordinary field when the client declares the capability; the link stays for clients that do not. | The AI client shows the request natively; nothing secret reaches the model |
| A7 | **The plan is data a UI draws and an engine runs** (the operator, 2026-12-23: "truly ui driven experience where we have the plugin offer the ability to be transparently showing whatever AI is handling the deployment"; POA&M 246). Every step of `deploy/setup.json` has a `kind` (`ai`: the AI or the UI's engine runs it; `operator`: the person does it from its links; `check`), a one-line `title`, its `depends_on`, and an `ai` step's command as data: `run` at `where` (`here` or `server`, never an `ssh` line to parse), inside `upload` (a folder of this repository copied to the server first), `as` root (the engine adds `sudo -n`). Every `secret` input is typed on its step's `paste_on` page or at a prompt in the operator's own terminal. The shape is `deploy/setup.schema.json`, written by hand (the file is data, not a type's output) and held by the runbook test; `SETUP.md` says the same in prose, for a client with no UI. | Whichever AI drives the install, the person sees the same steps, and the commercial `instance` job (ADR 0032) runs the same file |
| A8 | **Every link the operator opens comes from data, never from memory** (the operator, 2026-12-23: "the correct steps and API links to paste in chat for the operator to easily click and fulfill"; POA&M 247). A provider's page is its catalog entry's (`links`, by link id: `create`, where the credential is made, pre-filled only where the vendor documents how; `docs`, the page that documents it; `read`, the day; `params`, every query parameter it sets); the runbook's own pages outside any provider (the Public Suffix List) are `setup.json`'s `links`; a step names either by reference (`catalog:<kind>/<id>#<link-id>`, `setup:<id>`) or a hub `route`, and the secret's page is its `paste_on`. Verified 2026-12-23 on each vendor's documentation: Cloudflare's token template URL (`permissionGroupKeys`, `accountId`, `zoneId`, `name`: developers.cloudflare.com, "API token template URLs"); GitHub's classic token `scopes` (docs.github.com, "Working with the Container registry", which also says the registry takes only a token (classic)); every other create link a vendor page with no parameter, several reached by steps the vendor's docs give but no address (written in the entry's `gaps`). | No AI invents a URL, and a vendor's change is fixed in one file |
| A9 | **The VM is made ready for the AI's install; the install stays the AI's** (the operator, 2026-12-23: "so we have it so it is truly tailored to be deployed via AI"; POA&M 248). `deploy/cloud-init.yaml`, pasted as the VM's user data on the operator's own host or a cloud, leaves Ubuntu 24.04 LTS with the SSH user `deploy` and the operator's key, passwordless sudo, no password or root sign-in, Docker from Docker's repository (as `install.sh` installs it), ufw letting in 22, 80 and 443 only, unattended security updates and the host name; nothing of the product. The install is not in it: it needs the `ask` inputs, and the commercial edition's registry login a `page` secret that user data would hold in the clear in the host's metadata. ADR 0031 rejected cloud-init alone for provisioning (nothing to observe or resume); this file provisions nothing. S13's install from user data is POA&M 19, still open. Before the install, the plan's `preflight` (`deploy/compose/preflight.sh`) checks each of these over SSH and says what is missing in words the AI passes on. | The operator rebuilds the VM from one file and the AI's install line works the first time |
| A6 | **No step needs the operator's terminal except two:** making the server (their cloud account) and logging the server into the image registry with their token. Everything else is the AI over SSH, or the operator on their own page. | Turnkey for a person and for an AI alike |
| A10 | **The setup is a run the operator watches and steers, whichever AI drives it** (the operator, 2026-12-23: "it needs to be truly ui driven experience where we have the plugin offer the ability to be transparently showing whatever AI is handling the deployment whether custom/openAI codex/chatgpt muse ministral, z, claude, grok"; and: "so the link does not trigger their guardrails"). `devagotchi mcp --deploy` serves the plan as tools (`deploy_plan_get`, `deploy_run_start`, `deploy_step_run`, `deploy_step_report`, `deploy_run_wait`, `deploy_run_finish`, with `deploy_run_get` and `deploy_view_link`); the commands are the plan's, run as jobs of the person's own broker over SSH to the server they named; one view, `ui://devagotchi/deploy` where the client renders MCP Apps and the same file as a page on `127.0.0.1` everywhere, shows the driver (the client's name and version from `initialize`, the model as the AI states it), the plan to approve, every step with what it runs and printed, the operator's buttons and links, and the claim link as its big button; the operator approves the whole plan before the first command, runs a step themselves with Run it, pauses or stops; the run is recorded on their computer. Code: `engine/deploy`, `interfaces/mcp/src/deploy`, `ui/src/views/deploy`, `plugins/devagotchi-deploy` | Every client: the view where it renders one, the page where it does not, the same buttons in both ([which clients render views](../../clients/research/2026-12-23-ai-clients-and-live-views.md)); legitimate to every AI's own rules, never around them ([what they ask about](../../clients/research/2026-12-23-ai-deployment-guardrails.md)): no remote script piped to a shell (this build's files, each checked by SHA-256 on the server), the person's say before anything runs, no secret through the AI, links on the provider's own site, honest tool words |

## Checklist

| Id | Item | Done when | Status |
|---|---|---|---|
| S1 | `deploy/SETUP.md` and `deploy/setup.json` (A1, A2), held to the installer by a test | an AI given only the repository asks for exactly the `ask` inputs and nothing else | written 2026-12-18 |
| S2 | The commercial repository's `AGENTS.md` and README send an AI to `core/deploy/SETUP.md` with `--track ghcr.io/devagotchi/devagotchi-cloud:main` | an AI given only the commercial repository reaches S1 | built 2026-12-18 (devagotchi-cloud 4797219 `AGENTS.md`; core's `AGENTS.md` points at the runbook too) |
| S3 | Postgres 19 in the stack: `compose.yaml` still defaults to `postgres:18` (found 2026-12-17); pinned by digest, with the upgrade of an 18 volume (commercial-launch 2.1) | a fresh install runs 19; an 18 install upgrades | new stacks: built 2026-12-18 (install.sh writes 19 by digest; a stack installed before keeps 18, written down, so an update cannot change the major under its data; `tests/install_env_keep.sh`); since POA&M 319 (2026-12-24, branch `database`) every major's image is the pgvector one by digest, defined once in `update.sh`, which moves a stack on the stock image to it in place, the major unchanged (`tests/postgres_vector_in_place.sh`); the 18 upgrade: to do |
| S4 | The claim makes the owner's own account on every hub, hosted or not; no built-in account; operators named at install leave the claim open ("First run") | a hosted hub's claim test: one page, the owner runs it | built 2026-12-19 |
| S5 | Recovery codes for the built-in account | | removed 2026-12-19 with the built-in account (A4) |
| S6 | The installer prints the claim link as a line an AI can read (`claim_url=…`), beside the person's words | S1's runbook hands it over without parsing prose | built 2026-12-18 (`claim_url=<link>`, held to the runbook by its test) |
| S7 | MCP 2025-11-25 and elicitation (A5) | Claude Code shows a provider token request as a URL elicitation; the model never sees the token | to do |
| S8 | A server with no domain yet: `install.sh` without `--domain` answers at `https://<IP>:<port>` with Caddy's self-signed certificate, prints its fingerprint and the setup link; a Let's Encrypt IP certificate where Caddy asks for one ("First run" 6) | S1 works when the operator has no domain | to do |
| S9 | DNS through the provider catalog: after the operator names the domain, its nameservers name the provider; the operator connects its token on the Providers page; the hub writes the records (platform-foundations P5, Cloudflare first) | the five hosts resolve without the operator editing DNS by hand | catalog built; adapter to do |
| S10 | The commercial image for arm64 as well as x86_64 | an arm64 server installs it | to do |
| S11 | End to end: a fresh server, an AI given only the commercial repository, the operator answering only what S1 asks | recorded once, every rough edge a row here | to do |
| S12 | Onboarding after the claim: the domain (its DNS records, or a DNS provider connected and the records written, S9), email delivery, sign-in methods; each skippable, each also on Cloud Admin → Settings ("First run" 5) | a fresh claim reaches a working domain and email from the screens alone | to do |
| S13 | The VM in one step: `deploy/cloud-init.yaml`, pasted as the provider's "user data" when the operator makes the VM (Ubuntu 24.04 LTS or Debian 12/13, x86_64 or arm64); it runs the installer and leaves the setup link where the operator's AI or terminal reads it | a VM made with it on two providers reaches the claim page with nothing typed on the server | to do: the VM made ready is S18 (A9); the install from user data is POA&M 19 |
| S14 | One name and one command on the server: everything under `devagotchi` (`/opt/devagotchi`, units `devagotchi-update` and `devagotchi-backup`, the Compose project, containers and volumes), and `/usr/local/bin/devagotchi`'s server verbs (`status`, `logs`, `update`, `backup`, `restore`, `claim-link`, `owner`, `uninstall`) wrapping Compose; an existing `/opt/devagotchi-hub` moved on update | `devagotchi claim-link` prints the setup link on a server; uninstall leaves the data unless asked | to do |
| S15 | The server hardened at install: only SSH, 80 and 443 open (ufw), unattended security updates on, a warning when SSH accepts passwords | a fresh install's open ports and settings checked by `devagotchi status` | to do for `install.sh`; a VM made from the cloud-init file is hardened so (S18), and the preflight warns of each that is not |
| S16 | The plan as data (A7): `kind`, `title`, `depends_on`, `where`, `upload`, `as`, `paste_on`, `secret`, `links`; `deploy/setup.schema.json` | the runbook test holds `setup.json` to the schema and refuses a run without `where` | built 2026-12-23 (POA&M 246, branch `ai-deploy-steps`) |
| S17 | Every operator step's links from the catalog (A8): `links` on each dns, sign-in, payments, sms and telemetry entry, `link_problems` and `Provider::link_url` in `engine/providers` | the catalog's tests: every entry of those kinds has `create` (or `read` with no vendor), every link on the entry's hosts and setting only the parameters it names | built 2026-12-23 (POA&M 247, branch `ai-deploy-steps`); the email entries' links are the mail work's |
| S18 | The VM made for the AI (A9): `deploy/cloud-init.yaml`, and the preflight `deploy/compose/preflight.sh` as the plan's step | cloud-init's own schema check passes; the runbook test finds only 22, 80 and 443 opened and Docker installed as the installer does; a VM made from it on the operator's own host passes the preflight with nothing missing (POA&M 250) | file and preflight built 2026-12-23 (POA&M 248, branch `ai-deploy-steps`): `cloud-init schema` 26.2 says valid; the preflight run in a bare Ubuntu 24.04 container says what is missing; no VM made from it yet |
| S19 | The plan's links and checklist held by the runbook test, and the AI with no UI told what to paste: every `catalog:` reference resolves for every entry it can name, every `setup:` link passes the catalog's link check, every route and `paste_on` is a page of the hub with the anchor it names, every secret's `paste_on` is the page whose form takes it (one table, `pages.rs` `TYPED_ON`, each row naming that form's code; the commercial edition's Revenue › Payments named with where it was read) or its step prompts for it in the operator's terminal, no step links a page the engine refuses that change on (a flag with a page of its own: the sign-up rule is Sign-ups', not Settings › Flags'), every secret is named in no command, every `hub_setup` is a setup step the hub reads, `SETUP.md`'s checklist is the steps in order; the connect skill sends an AI asked to set up a server to the runbook | `cargo test -p devagotchi --test setup_runbook` (20 tests); each rule seen failing when its fact is broken, the three wrong pages of the first checklist among them | built 2026-12-23 (POA&M 249, branch `ai-deploy-steps`) |
| S20 | The deploy engine (A10, POA&M 251): the plan read with every field it names, a step's commands from the plan and the inputs only (one `ssh`, the upload by `scp` into a folder per attempt and checked by `sha256sum -c`, `sudo -n` after its check), the run's rules (in order, the plan approved first, shown-first steps on the operator's Run it, their steps theirs, a failed step held for Try again, pause and stop), scrubbing, the record, the page on `127.0.0.1` (one-time link, session cookie, Host and Origin checks) | `cargo test -p devagotchi-deploy` | built 2026-12-23, branch `deploy-ui`: 32 passed on Windows; `tests/deploy_view.py` passed (120 s, a self-hosted hub set up to its claim on a local SSH server) |
| S21 | The tools for every MCP client (A10, POA&M 252): `devagotchi mcp --deploy` with its own tool list and budget, the view's own tools only to a client that renders views (`visibility: ["app"]`), the resource and its `_meta` | `cargo test -p devagotchi-mcp`; `tests/deploy_view.py` as a plain MCP client | built 2026-12-23, branch `deploy-ui`: 58 passed; the plain client's run passed |
| S22 | The view (A10, POA&M 253): ColdLight, one file for a chat and a page, every state a story, the MCP Apps handshake tested against the 2026-01-26 spec | `npm test`, `npm run test-stories`; `tests/deploy_view.py --shots` in Chromium at 390 and 1280 px | built 2026-12-23, branch `deploy-ui`: 986 and 2,624 passed; each stage shot and looked at |
| S23 | The plugin and its skill (A10, POA&M 254): `plugins/devagotchi-deploy` for Claude Code (its stdio server) and Codex (`codex mcp add devagotchi-deploy -- devagotchi mcp --deploy`), in both marketplaces | the plugin tests in `interfaces/mcp/src/deploy/tests.rs` and `engine/hub/src/mcp/tests/plugins.rs` | built 2026-12-23, branch `deploy-ui`: passed (hub suite 1,203 passed); `claude plugin validate`; `tests/plugins_connect.py` 294 steps passed with Claude Code 2.1.357 and Codex 0.177.4; installed in throwaway homes of both |
| S26 | A server reached by SSH password (POA&M 324): the password kept on the operator's own computer, before they have Vaultix, by a Vaultix-shaped reference (`vaultix://local/setup/servers/{server}#{server}_SSH_PASSWORD`, connections-gateway X5's shape) behind one seam (`devagotchi_vault::source::SecretSource`, the local store its one implementation; `engine/vault`, `devagotchi secret`; its key in the OS keychain, a 0600 file only where none exists), typed in its step's field on the run's page, every `ssh`/`scp` signed in with it through OpenSSH's own askpass (this binary, a one-time 127.0.0.1 channel, scrubbed at its source), then the operator's own key made, put on the server, proven alone and password logins turned off, each on their yes; `deploy_secret_list` and `deploy_secret_ask` name secrets, never answer one. Not a vault for the person (Vaultix is): no sharing, sync, rotation or vault screen | `cargo test -p devagotchi-vault`, `-p devagotchi-deploy`, `-p devagotchi-mcp`, `-p devagotchi --test secret_cli --test setup_runbook`; `tests/deploy_password.py` against an Ubuntu container taking passwords | built 2026-12-24, branch `local-vault` |
| S24 | Each client run for real (A10, POA&M 255): the view seen in a client that renders MCP Apps, the page from a terminal client, a real server set up from a real client | the operator's receipts here | to do |
