# Set up a Devagotchi server: instructions for an AI

The plan is data in `deploy/setup.json`, its shape `deploy/setup.schema.json`: each step `ai`, `operator` or `check`, with where its command runs. If a person gave you this repository (or the commercial one, `devagotchi/devagotchi-cloud`, whose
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
4. **Paste the claim link to the person now.** It is `exposed` by design (ADR 0020; the operator,
   2026-12-22: an accepted risk). The moment the installer prints `claim_url=<link>`, paste that
   link to the person in the chat, as it is, and tell them it is theirs. It is not a secret to keep
   from them; do not open it yourself. It works once and expires in one hour. On it they choose
   the password of the hub's built-in account (username `admin`), then make their own account.
   If it expires, or they get stuck, run `devagotchi hub claim-link --new` on the server and paste
   the fresh link; without `--new` the same command prints the live one again. The link is
   written on the hub's proven sign-in name, else its IP address, never a name that may point
   elsewhere. The store keeps only the code's hash. When the person cannot reach you before it
   expires, they need no one: the hub's claim page emails a fresh link to the owner address the
   install named (`owner_email`), and only there, once the hub has mail (`mail_account`).
5. **Connect only to a server the operator named.** Never SSH to a host you found or guessed.

## The inputs

| Input | Class | What to ask or do |
|---|---|---|
| `edition` | ask | "Is this the commercial service (the hosted product, from devagotchi-cloud) or a self-hosted hub for yourself?" |
| `domain` | ask | "Which domain will the product launch on?" The public site is that domain; the app is `app.` under it. |
| `server` | ask | "What is the server's IP address or host name?" It runs Debian or Ubuntu (the installer installs Docker on either) on x86_64 (the commercial image is x86_64 only today), with ports 80 and 443 open. |
| `ssh_user` | ask | "Which user do I sign in to it as over SSH?" |
| `owner_email` | ask | "What is your email address? If the claim link expires before you use it, the hub's claim page emails a fresh one there, and only there." The installer keeps it (`--owner-email`); Cloud Admin › Settings › Service shows it. Never shown on the claim page. |
| `github_user` | ask | Commercial only: "Which GitHub account may read the commercial image?" The registry login (step `registry`) is made as it; the operator types its token themselves. |
| `public_ip` | derived | The server's public IPv4 address: `server` when it is one; otherwise ask the operator for it (what DNS answers today is no proof, it may point elsewhere). The installer keeps it (`--ip`) and every host's record points there. A server with a public IPv6 address as well: add `--ipv6 <address>` to the install, and each host gets an AAAA record too. |
| `registry_token` | page | Commercial only: a GitHub token with `read:packages`. The operator runs the login on the server themselves (step `registry`). |
| `tenancy_domains` | derived | Commercial only: `hub.<domain>`, the suffix every customer's space answers under (`<name>.hub.<domain>`, a friendly random name, and the owner's own space at their username too), each with its AI address `https://<name>.hub.<domain>/mcp`. The installer writes it (`--tenancy-domains`, its default for a hosted hub) and keeps it on a re-run. |
| `dns_records` | derived | From `domain` and `public_ip`: A records for `domain`, `www.`, `app.`, `auth.`, `mcp.`, `api.` and `ops.` (the operations panel) under it, and for the commercial service the wildcard `*.hub.<domain>` (every space's address, one record), pointing at `public_ip`, DNS only (not proxied: the server's own Caddy holds the certificates, and AI clients must reach the hub itself for MCP and sign-in). The hub sets them once its DNS provider is connected (steps 5 and 6); with a provider it cannot set yet, it lists them and the operator adds them by hand. |
| `dns_provider` | derived | The catalog's DNS entry whose `nameservers` patterns match the domain's NS records (`dig +short NS <domain>`; Cloud Admin › Settings › DNS names it too), shown to the operator before it is used. None matches: the records are set by hand where the domain's DNS is answered. |
| `dns_token` | page | When the domain's DNS is at Cloudflare: an API token from Cloudflare's "Edit zone DNS" template with Zone › Zone › Read added, limited to the domain. The operator types it on the server at `providers connect`'s prompt (step 5), never in the conversation. |
| `mail_provider` | ask | "Which service sends your mail?" Any SMTP server works; Cloud Admin › Settings › Providers lists the others the hub knows (the provider catalog's email entries). |
| `mail_account` | page | The mail account the hub sends as (any SMTP server taking port 587 with STARTTLS: the provider catalog's `smtp` entry). The operator types its host, username and password at `providers connect smtp`'s prompts on the server (step 5), never in the conversation. Without it the claim page cannot email a fresh link, and says so. |
| `claim_url` | exposed | Printed by the installer as its last line. Paste it to the person now (rule 4): theirs, one use, one hour. |
| `builtin_password` | page | The built-in account's password, chosen by the person on the claim page. Never ask for it. Only the server resets it (`devagotchi hub builtin-password`). |
| `owner_account` | page | The person's own account, made on the claim page right after: username, email, first and last name, password, their age (18 or older). Never ask for any of it. Their own space answers at `<username>.hub.<domain>` from that moment. |
| `google_sign_in` | page | Optional: a Google OAuth client (a web application), its client ID and secret typed by the operator on the hub's sign-in settings (`/admin#sign-in`). |
| `github_sign_in` | page | Optional: a GitHub OAuth app, its client ID and secret typed by the operator on the hub's sign-in settings (`/admin#sign-in`). |
| `payment_keys` | page | Commercial only: the payment provider's keys (Stripe, the catalog's recommended entry), typed by the operator on the billing providers page. |
| `psl_request` | page | Commercial only, once: the operator's own pull request to the Public Suffix List for `hub.<domain>` (step 9), opened from their own GitHub account. You write its text and the DNS record; they submit it. |

## The steps

1. **Ask** `edition`, `domain`, `server`, `ssh_user` and `owner_email`, and work out `public_ip`.
   Repeat them back and wait for a yes.
2. **Connect.** `ssh <ssh_user>@<server> 'uname -m; . /etc/os-release; echo $ID $VERSION_ID'`:
   x86_64, and Debian or Ubuntu. Stop and tell the operator if not; another Linux needs Docker
   Engine with Compose 2.23 or later installed first, and the installer says so.
3. **Registry** (commercial only). Ask the operator to run, in their own terminal, on the server:
   `ssh <ssh_user>@<server> 'docker login ghcr.io -u <their GitHub user>'` and to paste the
   token at its prompt, not to you. Docker is installed by step 4 if missing; if `docker` is not
   found, run step 4 first and come back.
4. **Install.** Copy this repository's `deploy/compose` folder to the server and run, as root:
   - commercial: `install.sh --domain app.<domain> --hosts <domain> --ip <public_ip> --tenancy multi --tenancy-domains hub.<domain> --operators none --owner-email <owner_email> --track ghcr.io/devagotchi/devagotchi-cloud:main`
   - self-hosted: `install.sh --domain <domain> --ip <public_ip> --owner-email <owner_email>`
   Show the command first (rule 3). It installs Docker if missing, Postgres, Caddy with
   certificates for every host, a timer that follows each new image and rolls back an unhealthy
   one, and nightly backups. A commercial install starts with sign-ups closed: only someone with an
   invite code (Cloud Admin › Sign-ups › Invites) gets an account until the operator opens them.
   Every customer's space answers at its own address under `hub.<domain>` (`tenancy_domains`) once
   the wildcard `*.hub.<domain>` points at the server (step 6), each name with its own certificate
   on its first visit.
   Its last line is the claim link, `claim_url=<link>`, under what you do with it: paste it to the
   person now (rule 4, step 7). Caddy gets each host's certificate once its name resolves to the
   server, trying again on its own until then.
5. **DNS provider** (when the domain's DNS is at Cloudflare). Ask the operator to run, in their
   own terminal: `ssh -t <ssh_user>@<server> 'cd /opt/devagotchi-hub && docker compose exec hub
   devagotchi hub providers connect cloudflare --state-dir /var/lib/devagotchi --config
   /etc/devagotchi/hub.json'` and to type the token (`dns_token`) at its prompt, which does not
   show it. It checks the token with Cloudflare, keeps it sealed, and prints only its last
   characters. Another provider in the catalog connects the same way with its id; the hub sets
   Cloudflare's records itself and lists the others' to set by hand.
   Then the mail account (`mail_account`), the same way: ask the operator to run, in their own
   terminal, `ssh -t <ssh_user>@<server> 'cd /opt/devagotchi-hub && docker compose exec hub
   devagotchi hub providers connect smtp --state-dir /var/lib/devagotchi --config
   /etc/devagotchi/hub.json && docker compose restart hub'` and to type the mail account's host,
   username and password at its prompts. It keeps them sealed without trying them (the catalog's
   SMTP entry is proven by the first mail that goes out through it), and the restart puts it in
   force; the claim link survives a restart. From then on the claim page can email a fresh claim
   link to `owner_email`, and says so plainly if the mail server refuses it.
6. **DNS.** Run `ssh <ssh_user>@<server> 'cd /opt/devagotchi-hub && docker compose exec -T hub
   devagotchi hub dns status --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json'`
   and show the operator each host: `right`, `missing`, or `elsewhere` (another address, a CNAME
   or a proxied record), with what a fix would do. On their yes, run the same with `dns fix
   --yes` in place of `dns status`. It creates what is missing and moves what points at another
   address; a host behind a CNAME or a proxied record is left as it is unless the operator names
   it, and then `--replace <host>` is added for each one they name. It touches no other record,
   and each change is on the hub's audit chain. With a provider the hub cannot set yet, or none,
   the operator sets the records `dns status` lists by hand. Then check each name resolves to
   `public_ip` (`dig +short app.<domain>`, and for the commercial service
   `dig +short anything.hub.<domain>`, which the wildcard answers).
7. **Claim.** Paste the claim link to the person now (rule 4), saying in plain words: "This link
   is yours. It works once, for one hour. Open it, choose a password for the hub's built-in
   account, then make your own account." You do nothing on that page. If an hour passes first,
   run `devagotchi hub claim-link --new` on the server and paste the new link. If they cannot reach
   you then, they open the hub's `/claim` page themselves and press "Email me a fresh claim link":
   it goes to `owner_email` and works for one hour, beside any earlier link still live (at most three
   at once); the first one used claims the hub and ends the rest. A hub installed
   before `--owner-email` existed gets it once: run step 4's install command again with
   `--owner-email <owner_email>` (a re-run keeps everything else). If they lose access
   later: `devagotchi hub owner` on the server prints a one-time link for their own account, and
   `devagotchi hub builtin-password --password-stdin` sets the built-in account's password.
8. **Providers.** Tell the operator where to connect the other services the product runs on:
   Cloud Admin → Settings → Providers (email, text messages, sign-in, payments, telemetry, and
   DNS if it was not connected in step 5). Each key is typed there by the operator and checked by
   its provider. From then on the records are read and set again from Cloud Admin
   (`/api/v1/dns`) or on the server with `dns status` and `dns fix`.

9. **The Public Suffix List** (commercial only, once; `psl_request`). The operator submits it; you
   write it and never submit it yourself. The list's private section is for a domain that gives
   names to "mutually-untrusting parties": once `hub.<domain>` is on it, browsers treat every
   space's address as a site of its own, so no space can set a cookie for its neighbours or for the
   service (ADR 0027, "Addresses under a suffix of their own"). Its changes reach browsers slowly
   and cannot be hurried, so submit it when the suffix is chosen. Before it, check with the
   operator: `<domain>` is registered for more than two more years (the list requires it, and
   that more than one year stay left); a role address at the domain that they read, for the
   entry (`security@<domain>`); and a page or address where abuse is reported. The list refuses an
   entry made only to get around another party's limits (Let's Encrypt's 50 new certificates a
   week per registered domain, which it reads from this list, has its own form): this one is for
   the spaces' isolation, and its text says so.
   1. The operator forks `github.com/publicsuffix/list` and adds, inside `===BEGIN PRIVATE
      DOMAINS===`, sorted by the organisation's name among the others (not at the end):

      ```
      // <Product> : https://<domain>/
      // Submitted by <their name> <security@<domain>>
      hub.<domain>
      ```

   2. They open the pull request with the list's template, its sections answered so (each in their
      own words where it asks for a number or a contact):
      - **Description of Organization:** "<Product> is a service that connects a person's AI apps
        (Claude, ChatGPT, Codex and others) to their own computers through one address. Each
        customer gets a space of their own with its own address under hub.<domain>, made the
        moment they sign up. <Organisation> runs the service at https://<domain>/."
      - **Organization Website:** `https://<domain>/`.
      - **Reason for PSL Inclusion:** "Every customer's space has its own name under hub.<domain>
        (`<name>.hub.<domain>`), and the customers are mutually untrusting: one space must not be
        able to set or read cookies or storage for another, nor for the service's own names under
        <domain>. The service's own cookies are host-only (`__Host-`), but an entry here covers every
        cookie and storage a space's pages could set, now and as customers shape their own pages.
        This is the same reason github.io and vercel.app are listed. hub.<domain> serves nothing
        but customers' spaces."
      - **Third-party limits:** "None is worked around. Let's Encrypt counts certificates per
        registered domain from this list; that is a consequence, not the reason, and its own
        override form is the way for that."
      - **Number of thousands of distinct users:** the true number of spaces under the suffix; for
        a new service, say plainly that it is new and how many there are.
      - **Abuse contact:** the page or address the operator gives, with `abuse@<domain>` and
        `security@<domain>` answered, and `https://<domain>/.well-known/security.txt` naming the
        contact.
      - **DNS verification:** `dig +short TXT _psl.hub.<domain>` answering the pull request's
        address.
   3. Once the pull request has its number, the record that proves it is theirs, one TXT record
      kept as long as the entry is listed, set at the DNS provider (by hand, or `devagotchi hub
      dns` once it sets TXT records):

      ```
      _psl.hub.<domain>.  TXT  "https://github.com/publicsuffix/list/pull/<number>"
      ```

      Check it with `dig +short TXT _psl.hub.<domain>`; it must answer exactly that address.

   For this product's own service the entry is `// Devagotchi : https://devagotchi.com/`, the
   operator's name and `security@devagotchi.com`, then `hub.devagotchi.com`, and the record
   `_psl.hub.devagotchi.com. TXT "https://github.com/publicsuffix/list/pull/<number>"`. The later
   `shippin.to` (ADR 0027) is its own pull request and record, `_psl.shippin.to`, once it serves
   nothing but customers' spaces.

## When something fails

Stop, show the operator what failed and its output, and do not try a different way on your own.
The installer can be run again safely: it keeps the data and what was set before.
