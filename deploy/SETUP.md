# Set up a Devagotchi server: instructions for an AI

If a person gave you this repository (or the commercial one, `devagotchi/devagotchi-cloud`, whose
`core` folder is this one) and asked you to set it up, this is the path. Read all of it before you
run anything. The steps, their commands and their inputs are also in `deploy/setup.json`, which a
program can follow; this file and that one say the same thing.

## Rules you follow

1. **Never assume an input.** Each input below has a class. For every `ask` input, ask the
   operator and use exactly what they answer: the domain the product launches on, their email,
   the server's address and SSH user, the edition. Do not infer one from the repository, from a
   previous conversation, from DNS, or from an example. If an answer is unclear, ask again.
2. **Never ask for a secret in the conversation.** A `page` input is typed by the operator only:
   on their own page (the claim link, the Providers screen) or in their own terminal (the
   registry login, the DNS provider's token at `providers connect`'s prompt, which does not show
   it). If the
   operator pastes a secret into the conversation anyway, tell them to make a new one, because it
   is no longer secret.
3. **Show before you act.** A `derived` value (the DNS records, the installer's command line) is
   shown to the operator, with what it will do, before you use it.
4. **The claim link is yours to pass on.** It is `exposed` by design: it is the owner's, so you
   hand it to them in the chat and they click it, creating their own owner account (the operator,
   2026-12-20). It works once, for 24 hours. A restart or a redeploy prints the same link again
   until it is used (POA&M 86), so the link you handed over keeps working; on the server,
   `devagotchi hub claim-link` prints it again and `--new` replaces it. The store keeps only its
   hash (`.ai/areas/deploy/ai-operated-deployment.md`, "First run").
5. **Connect only to a server the operator named.** Never SSH to a host you found or guessed.

## The inputs

| Input | Class | What to ask or do |
|---|---|---|
| `edition` | ask | "Is this the commercial service (the hosted product, from devagotchi-cloud) or a self-hosted hub for yourself?" |
| `domain` | ask | "Which domain will the product launch on?" The public site is that domain; the app is `app.` under it. |
| `server` | ask | "What is the server's IP address or host name?" It runs Debian or Ubuntu (the installer installs Docker on either) on x86_64 (the commercial image is x86_64 only today), with ports 80 and 443 open. |
| `ssh_user` | ask | "Which user do I sign in to it as over SSH?" |
| `public_ip` | derived | The server's public IPv4 address: `server` when it is one; otherwise ask the operator for it (what DNS answers today is no proof, it may point elsewhere). The installer keeps it (`--ip`) and every host's record points there. A server with a public IPv6 address as well: add `--ipv6 <address>` to the install, and each host gets an AAAA record too. |
| `registry_token` | page | Commercial only: a GitHub token with `read:packages`. The operator runs the login on the server themselves (step `registry`). |
| `dns_records` | derived | From `domain` and `public_ip`: A records for `domain`, `www.`, `app.`, `auth.`, `mcp.`, `api.` and `ops.` (the operations panel) under it, pointing at `public_ip`, DNS only (not proxied: the server's own Caddy holds the certificates, and AI clients must reach the hub itself for MCP and sign-in). The hub sets them once its DNS provider is connected (steps 5 and 6); with a provider it cannot set yet, it lists them and the operator adds them by hand. |
| `dns_token` | page | When the domain's DNS is at Cloudflare: an API token from Cloudflare's "Edit zone DNS" template with Zone › Zone › Read added, limited to the domain. The operator types it on the server at `providers connect`'s prompt (step 5), never in the conversation. |
| `claim_url` | exposed | Printed by the installer. Hand it to the operator. |
| `owner_account` | page | The operator's own passkey, or email and password, made on the claim page. Never ask for either. |

## The steps

1. **Ask** `edition`, `domain`, `server` and `ssh_user`, and work out `public_ip`. Repeat them
   back and wait for a yes.
2. **Connect.** `ssh <ssh_user>@<server> 'uname -m; . /etc/os-release; echo $ID $VERSION_ID'`:
   x86_64, and Debian or Ubuntu. Stop and tell the operator if not; another Linux needs Docker
   Engine with Compose 2.23 or later installed first, and the installer says so.
3. **Registry** (commercial only). Ask the operator to run, in their own terminal, on the server:
   `ssh <ssh_user>@<server> 'docker login ghcr.io -u <their GitHub user>'` and to paste the
   token at its prompt, not to you. Docker is installed by step 4 if missing; if `docker` is not
   found, run step 4 first and come back.
4. **Install.** Copy this repository's `deploy/compose` folder to the server and run, as root:
   - commercial: `install.sh --domain app.<domain> --hosts <domain> --ip <public_ip> --tenancy multi --operators none --track ghcr.io/devagotchi/devagotchi-cloud:main`
   - self-hosted: `install.sh --domain <domain> --ip <public_ip>`
   Show the command first (rule 3). It installs Docker if missing, Postgres, Caddy with
   certificates for every host, a timer that follows each new image and rolls back an unhealthy
   one, and nightly backups. It ends by printing the claim link on a line of its own,
   `claim_url=<link>`; keep it for step 7. Caddy gets each host's certificate once its name
   resolves to the server, trying again on its own until then.
5. **DNS provider** (when the domain's DNS is at Cloudflare). Ask the operator to run, in their
   own terminal: `ssh -t <ssh_user>@<server> 'cd /opt/devagotchi-hub && docker compose exec hub
   devagotchi hub providers connect cloudflare --state-dir /var/lib/devagotchi --config
   /etc/devagotchi/hub.json'` and to type the token (`dns_token`) at its prompt, which does not
   show it. It checks the token with Cloudflare, keeps it sealed, and prints only its last
   characters. Another provider in the catalog connects the same way with its id; the hub sets
   Cloudflare's records itself and lists the others' to set by hand.
6. **DNS.** Run `ssh <ssh_user>@<server> 'cd /opt/devagotchi-hub && docker compose exec -T hub
   devagotchi hub dns status --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json'`
   and show the operator each host: `right`, `missing`, or `elsewhere` (another address, a CNAME
   or a proxied record), with what a fix would do. On their yes, run the same with `dns fix
   --yes` in place of `dns status`. It creates what is missing and moves what points at another
   address; a host behind a CNAME or a proxied record is left as it is unless the operator names
   it, and then `--replace <host>` is added for each one they name. It touches no other record,
   and each change is on the hub's audit chain. With a provider the hub cannot set yet, or none,
   the operator sets the records `dns status` lists by hand. Then check each name resolves to
   `public_ip` (`dig +short app.<domain>`).
7. **Claim.** Give the operator the claim link. On it they create their own owner account (a
   passkey, or an email and password); there is no built-in or default account. You do nothing on
   that page. If they lose access later, `devagotchi hub owner` on the server prints a one-time
   link that gives the owner a new sign-in.
8. **Providers.** Tell the operator where to connect the other services the product runs on:
   Cloud Admin → Settings → Providers (email, text messages, sign-in, payments, telemetry, and
   DNS if it was not connected in step 5). Each key is typed there by the operator and checked by
   its provider. From then on the records are read and set again from Cloud Admin
   (`/api/v1/dns`) or on the server with `dns status` and `dns fix`.

## When something fails

Stop, show the operator what failed and its output, and do not try a different way on your own.
The installer can be run again safely: it keeps the data and what was set before.
