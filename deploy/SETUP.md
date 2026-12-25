# Set up a Devagotchi server: instructions for an AI

If a person gave you this repository (or the commercial one, `devagotchi/devagotchi-cloud`, whose
`core` folder is this one) and asked you to set it up, this is the path. Read all of it before you
run anything. The plan is data in `deploy/setup.json` (its shape: `deploy/setup.schema.json`): its
inputs, and its steps in order, each one `ai` (you run it), `operator` (the person does it, from
its links) or `check`. A client with a UI draws that plan and shows the person each step as it
happens, whichever AI drives it; this file says the same thing in prose, for you and for a client
with no UI. The two are held together by `apps/devagotchi/tests/setup_runbook.rs`.

## Rules you follow

1. **Never assume an input.** Each input below has a class. For every `ask` input, ask the
   operator and use exactly what they answer: the domain the product launches on, their email,
   the server's address and SSH user, the edition. Do not infer one from the repository, from a
   previous conversation, from DNS, or from an example. If an answer is unclear, ask again.
2. **Never ask for a secret in the conversation.** A `secret` input is typed by the operator only:
   on the hub page its step names (`paste_on`: the claim page, Cloud Admin › Settings › Providers)
   or at a prompt in their own terminal (the registry login, `providers connect`'s prompts, which
   do not show it). If the operator pastes a secret into the conversation anyway, tell them to make
   a new one, because it is no longer secret.
3. **Show before you act.** A `derived` value (the DNS records, the installer's command line) is
   shown to the operator, with what it will do, before you use it. A step marked `show_first`
   waits for their yes.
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
6. **Paste links from the plan, never from memory.** Each operator step names its links: a
   provider's page is its catalog entry's (`catalog:<kind>/<id>#<link-id>`, in
   `services/ops/providers/catalog/`; `create` falls back to the entry's `get_credentials.url`), the
   runbook's own are `setup:<link-id>` (`links` in `setup.json`), and a hub page is its `route`, on
   the hub's own address. Each was read on its vendor's documentation on the day it names.

## The inputs

| Input | Class | What to ask or do |
|---|---|---|
| `edition` | ask | "Is this the commercial service (the hosted product, from devagotchi-cloud) or a self-hosted hub for yourself?" |
| `domain` | ask | "Which domain will the product launch on?" The public site is that domain; the app is `app.` under it. |
| `server` | ask | "What is the server's IP address or host name?" It runs Ubuntu 26.04 LTS (the one to choose: below), 24.04 LTS or 22.04 LTS, or Debian 13 or 12, on x86_64 (the commercial image is x86_64 only today), with ports 22, 80 and 443 open. A VM made for this: [the cloud-init file](cloud-init.yaml) (below). |
| `ssh_user` | ask | "Which user do I sign in to it as over SSH? root is fine: then I make you an admin user of your own and close root's SSH login." A VM made from the cloud-init file has the admin it names (`admin` unless the operator changed it). |
| `login` | derived | Never asked and never said by you: the server says it (step `server_login`, a `login=` line). `root`, `sudo` (sudo asks no password), `sudo_password` or `no_sudo`; the plan's steps branch on it ("Who I sign in as", below). |
| `server_os` | derived | The server's system and version from its `/etc/os-release` (step `server_login`, an `os=` line), shown to the operator; the preflight refuses one that is not supported. |
| `admin_user` | ask | Only when `login` is `root`: "What username should your own admin have?" Lowercase letters, digits, `-` and `_`, a letter first, at most 32, not `root`; the server's check refuses a name it already has. |
| `admin_ssh` | ask | Only when `login` is `root`: "Which SSH key may sign in as your admin? Say `same` for the key I sign in to root with now, or paste one public key line." A public key is no secret; never ask for a private one. |
| `owner_email` | ask | "What is your email address? If the claim link expires before you use it, the hub's claim page emails a fresh one there, and only there." The installer keeps it (`--owner-email`); Cloud Admin › Settings › Service shows it. Never shown on the claim page. |
| `github_user` | ask | Commercial only: "Which GitHub account may read the commercial image?" The registry login (step `registry`) is made as it; the operator types its token themselves. |
| `ssh_auth` | ask | "How do you sign in to the server over SSH: with an SSH key on this computer, or with a password?" Either works: with `password`, the run signs in with the password kept on the operator's computer (`ssh_password`, below) and offers to put their own key on the server and turn password logins off. |
| `ssh_password` | page | With `ssh_auth` password: the SSH user's password, typed by the operator in the field of step `ssh_password` on this computer's run page (or at `devagotchi secret set`'s hidden prompt), kept on their computer as `vaultix://local/setup/servers/<server>#<SERVER>_SSH_PASSWORD`. Never in the conversation: every command on the server signs in with it through ssh's own askpass, here, and it is taken out of everything ssh prints. |
| `ssh_public_key` | derived | With `ssh_auth` password: the public line of the operator's own SSH key, printed by step `ssh_key` (`devagotchi secret ssh-key`, which makes `~/.ssh/id_ed25519` when they have none). No secret: the private key never leaves their computer. |
| `public_ip` | derived | The server's public IPv4 address: `server` when it is one; otherwise ask the operator for it (what DNS answers today is no proof, it may point elsewhere). The installer keeps it (`--ip`) and every host's record points there. A server with a public IPv6 address as well: add `--ipv6 <address>` to the install, and each host gets an AAAA record too. |
| `registry_token` | page | Commercial only: a GitHub token (classic) with `read:packages`, from its create link (GitHub's container registry takes no fine-grained token). The operator runs the login on the server themselves and types it at its prompt (step `registry`). |
| `tenancy_domains` | derived | Commercial only: `hub.<domain>`, the suffix every customer's space answers under (`<name>.hub.<domain>`, a friendly random name, and the owner's own space at their username too), each with its AI address `https://<name>.hub.<domain>/mcp`. The installer writes it (`--tenancy-domains`, its default for a hosted hub) and keeps it on a re-run. |
| `dns_records` | derived | From `domain` and `public_ip`: A records for `domain`, `www.`, `app.`, `auth.`, `mcp.`, `api.` and `ops.` (the operations panel) under it, and for the commercial service the wildcard `*.hub.<domain>` (every space's address, one record), pointing at `public_ip`, DNS only (not proxied: the server's own Caddy holds the certificates, and AI clients must reach the hub itself for MCP and sign-in). The hub sets them once its DNS provider is connected (steps `dns_token` and `dns_fix`); with a provider it cannot set yet, it lists them and the operator adds them by hand. |
| `dns_provider` | derived | The catalog's DNS entry whose `nameservers` patterns match the domain's NS records (`dig +short NS <domain>`; Cloud Admin › Settings › DNS names it too), shown to the operator before it is used. None matches: the records are set by hand where the domain's DNS is answered. |
| `dns_token` | page | When `dns_provider` is in the catalog: an API token from its create link (Cloudflare's opens Create Token with DNS Edit and Zone Read filled in), limited to the domain. The operator pastes it on Cloud Admin › Settings › Providers (step `dns_token`), never in the conversation. |
| `mail_provider` | ask | "Which service sends your mail?" Any SMTP server works; Cloud Admin › Settings › Providers lists the others the hub knows (the provider catalog's email entries). |
| `mail_account` | page | The mail account the hub sends as (any SMTP server taking port 587 with STARTTLS: the provider catalog's `smtp` entry). The operator types its credentials on Cloud Admin › Settings › Providers (step `mail`), or before the claim at `providers connect smtp`'s prompts on the server (step `mail_at_install`), never in the conversation. Without it the claim page cannot email a fresh link, and says so. |
| `claim_url` | exposed | Printed by the installer as its last line. Paste it to the person now (rule 4): theirs, one use, one hour. |
| `builtin_password` | page | The built-in account's password, chosen by the person on the claim page. Never ask for it. Only the server resets it (`devagotchi hub builtin-password`). |
| `owner_account` | page | The person's own account, made on the claim page right after: username, email, first and last name, password, their age (18 or older). Never ask for any of it. Their own space answers at `<username>.hub.<domain>` from that moment. |
| `google_sign_in` | page | Optional: a Google OAuth client (a web application), its client ID and secret typed by the operator on Cloud Admin › Settings › Sign-in, its Google card (`/admin#sign-in-google`: the hub's server-drawn settings page; no page of the app takes sign-in clients yet). |
| `github_sign_in` | page | Optional: a GitHub OAuth app, its client ID and secret typed by the operator on Cloud Admin › Settings › Sign-in, its GitHub card (`/admin#sign-in-github`). |
| `payment_keys` | page | Commercial only: the payment provider's keys (Stripe, the catalog's recommended entry), typed by the operator on Cloud Admin › Revenue › Payments (`/cloud/revenue/payments`, the commercial edition's page: core serves none), which checks them with the provider first. |
| `psl_request` | page | Commercial only, once: the operator's own pull request to the Public Suffix List for `hub.<domain>` (step 9), opened from their own GitHub account. You write its text and the DNS record; they submit it. |

## A VM made for the AI

When the operator makes a new VM for this (step `prepare_vm`), [`deploy/cloud-init.yaml`](cloud-init.yaml)
makes a fresh Ubuntu VM ready for your install line, and nothing else: the operator's own admin
user with their public key and sudo that asks no password, no password sign-in and no root
sign-in, Docker Engine with its Compose plugin from Docker's own repository (as `install.sh`
installs them), the firewall (ufw) letting in 22, 80 and 443 only, unattended security updates,
and the host name. Nothing of the product: the install stays yours, with the inputs above.

**Which Ubuntu: 26.04 LTS.** It is the long-term support release of 2026: five years of security
updates, where an interim release such as 26.10 has nine months (Ubuntu's release cycle,
`setup:ubuntu-releases`, read 2026-12-24). Docker Engine's own packages are published for it:
Docker's install page (`setup:docker-ubuntu`, read 2026-12-24) lists Ubuntu Stonking 26.10, Resolute
26.04 (LTS), Noble 24.04 (LTS) and Jammy 22.04 (LTS), and its Debian page Trixie 13 and Bookworm 12.
The preflight takes exactly those, warns on 26.10 (it works, but its updates end in July 2027), and
refuses any other system with the list. Tell the operator in those words if they ask for "26.10
LTS": there is no such release; 26.04 is the LTS.

On their own host or at a cloud, the operator:

1. Changes the file's three `CHANGE` lines, and nothing else: their admin's username (the one
   input: you sign in as it, and it becomes root through sudo), their own SSH public key (the
   contents of the `.pub` file on the computer you run on; never a private key), and the host name.
2. Makes the VM from an Ubuntu 26.04 LTS cloud image and gives the file as its user data: the
   "user data" or "cloud-init" field of a cloud's create-server form, or a hypervisor's cloud-init
   drive (a NoCloud seed: the file as `user-data`, beside a `meta-data` file naming the
   `instance-id`). Ports 22, 80 and 443 reach the VM from the internet (a router's forwarding, or
   the host's own firewall, are the operator's).
3. Waits for its first boot to finish (`cloud-init status --wait` on the VM says `done`), and tells
   you its address (`server`) and the user (`ssh_user`: the admin's username they wrote in it).

To rebuild the VM, they make it again from the same file: your install line works the same.

## Who I sign in as

A server is often handed over with root alone: a cloud's root login, or a VM made by hand. The
run takes that off the operator's hands. Its first step on the server (`server_login`) changes
nothing: `bash admin.sh who`, run as `ssh_user`, prints `login=` and `os=`, and the plan's steps
branch on `login`:

- **`root`**: you ask the operator for their admin's username and its key (step `admin_ask`:
  `admin_user` and `admin_ssh`; the server's check refuses `root` and a name it already has).
  Then, each shown first and on their yes: `admin_make` makes the user, gives it sudo with no
  password through one file in `/etc/sudoers.d` checked by `visudo -c` before it is put in place,
  and installs the key (`same`: the keys root signs in with now). `admin_login` proves a new SSH
  login as the admin with `sudo -n true` before anything else changes; if it fails, nothing about
  root has changed and the run holds with that reason. Only then `root_close`, from the admin's
  own login, turns off root's SSH login and password logins in `/etc/ssh/sshd_config.d`, checks
  it with `sshd -t` and reloads the SSH daemon. Every later step signs in as the admin, with
  `sudo -n` where it needs root, and `ssh_user` is the admin from then on.
- **`sudo`** (sudo asks no password): nothing to change; on to the preflight.
- **`sudo_password`**: you never type or see a password. Step `sudo_password` gives the operator
  the one line, run in their own terminal, that lets the user use sudo without one (its links:
  sudo's own manual on `NOPASSWD` and `visudo`); they press I've done it, and its check runs.
- **`no_sudo`**: step `no_sudo` tells the operator to start again signed in as root (the easiest),
  or to paste the lines it gives in a root shell of their own; then its check runs.

The words each of these steps shows the operator (what it does, why, what they do) are the plan's
`do`, filled in with their answers.

## Signing in with a password

Most people reach their server with a username and a password, not a key. That works here, and the
password never passes through you or the chat:

- **Where it is kept.** On the operator's own computer, by `devagotchi secret`, in the Devagotchi
  state folder (`.userdata/secrets`): what the setup needs before they have Vaultix, not a vault
  of its own. Each secret is named as Vaultix names one, `vaultix://<project>/<environment>/<path>#<NAME>`
  (the setup's own are `vaultix://local/setup/...`, the name written like an environment variable,
  `VM140_SSH_PASSWORD`), so their Vaultix can hold it later with nothing renamed. It is kept
  encrypted (AES-256-GCM), and the key that opens it is held by the computer's own keychain
  (Windows Credential Manager, the macOS Keychain, the Secret Service on a Linux desktop); a
  computer with none keeps it in a file only its owner may read, and `devagotchi secret list` says so.
- **How it is filled.** Step `ssh_password` shows a field on the run's page on this computer: the
  operator types the password there (or at `devagotchi secret set NAME --for servers/<server>`'s
  hidden prompt in their own terminal). You only ever say its name; `deploy_secret_list` lists the
  references, and `deploy_secret_ask` puts a field on the page for any other secret by name.
- **How it is used.** Every `ssh` and `scp` of the run is started through this program
  (`devagotchi secret ssh <reference> -- ssh ...`), which hands the password to OpenSSH's own
  askpass (`SSH_ASKPASS`, `SSH_ASKPASS_REQUIRE=force`) over a one-time channel on 127.0.0.1, once,
  and takes it out of everything ssh prints: it is never on a command line, in an environment
  variable, in a file in the clear, in the run's record or in an answer.
- **Then off with passwords.** Once in, the run offers, each shown first: the operator's own SSH
  key made on their computer if they have none (`ssh_key`), put on the server (`ssh_key_install`),
  proven by signing in with it alone (`ssh_key_login`), and password logins turned off
  (`ssh_passwords_off`: a file in `/etc/ssh/sshd_config.d`, checked by `sshd -t` first). From then
  on `ssh <ssh_user>@<server>` from their computer uses the key by itself. Signed in as root with
  a password, the key put on the server is the one `admin_ssh` `same` gives the admin (above);
  `root_close` then closes root's login and passwords alike, and once the run signs in as the
  admin it signs in with keys alone (`ssh_auth` becomes `key`, so `ssh_passwords_off` is skipped).

What it cannot do: a program that already runs as the same account with a shell of its own can
reach what that account can, the keychain included, as with any password manager.

## The preflight check

Before the install (step `preflight`) you copy `deploy/compose` to the server and run
`bash preflight.sh --edition <edition>` there as the SSH user. It changes nothing. It prints one
`key=value` line per fact: `root` (yes, or `sudo` without a password), `arch`, `os`, `os_support`
(`lts`, `interim` with a warning, `stable` for Debian, or `no`: missing, with the supported list), `docker` and
`compose` (2.23 or later), `port_80` and `port_443` (free, or a hub's Caddy already), `firewall`
and `firewall_22`, `_80`, `_443`, `ssh_password_auth`, `unattended_upgrades`, `memory_mb`,
`disk_free_gb`, `reaches_registry` and `reaches_docker_packages`; then a `missing=` line for each
thing the install cannot go without, a `warn=` line for each it can, and last `preflight=ready` or
`preflight=missing`. Tell the operator each `missing=` and `warn=` line's words as they are, and
stop on `preflight=missing` until they say it is fixed. A VM made from the cloud-init file has
nothing missing and nothing to warn about.

## The checklist

The plan's steps, in order, as `deploy/setup.json` holds them (a test keeps this list the same):

1. Make a fresh Ubuntu 26.04 LTS VM with the cloud-init file (optional) (`prepare_vm`, operator, optional)
2. Tell me the edition, the domain, the server, its SSH user and your email (`ask`, operator)
3. Type your server's password on this page: it stays on this computer, never the chat (`ssh_password`, operator, when ssh_auth == password)
4. Find your SSH key, or make you one (`ssh_key`, ai, when ssh_auth == password)
5. Find out who I sign in as, and which system your server runs (`server_login`, ai)
6. Put your SSH key on the server, signed in with your saved password (`ssh_key_install`, ai, optional, when ssh_auth == password)
7. Prove your key signs in, before passwords are turned off (`ssh_key_login`, ai, optional, when ssh_auth == password)
8. Let your user use sudo without its password: one line, in your own terminal (`sudo_password`, operator, when login == sudo_password)
9. Give your user sudo, or start again signed in as root (`no_sudo`, operator, when login == no_sudo)
10. Choose your admin's username: I make it in place of root (`admin_ask`, operator, when login == root)
11. Make your admin, with sudo and your SSH key (`admin_make`, ai, when login == root)
12. Prove your admin signs in and becomes root, before root's login changes (`admin_login`, ai, when login == root)
13. Close root's SSH login and password logins (`root_close`, ai, when login == root)
14. Turn password logins off: from now on only your key signs in (`ssh_passwords_off`, ai, optional, when ssh_auth == password)
15. Check the server is ready for the install (`preflight`, ai)
16. Make a GitHub token that can read the image, and log the server in (`registry`, operator, when edition == commercial)
17. Install the hub on the server (`install`, ai)
18. Connect mail on the server now, if you may miss the claim link's hour (optional) (`mail_at_install`, operator, optional)
19. Open your claim link: choose the spare password, then make your account (`claim`, operator)
20. Make a DNS token at your DNS provider and paste it on Providers (`dns_token`, operator, when dns_provider is in the catalog)
21. Read each host's DNS record and say what a fix would do (`dns`, ai)
22. Set the domain's records through the DNS provider, on your yes (`dns_fix`, ai)
23. Connect the service that sends your mail, on Providers (`mail`, operator)
24. Choose who may sign up (`sign_ups`, operator, when edition == commercial)
25. Offer Sign in with Google (optional) (`sign_in_google`, operator, optional)
26. Offer Sign in with GitHub (optional) (`sign_in_github`, operator, optional)
27. Save the plans you sell (`plans`, operator, when edition == commercial)
28. Connect payments (`payments`, operator, when edition == commercial)
29. Connect the rest you use: text messages, telemetry (optional) (`providers`, operator, optional)
30. Submit hub.<domain> to the Public Suffix List, once (`public_suffix_list`, operator, when edition == commercial)

A step whose `when` does not hold is skipped, and counts as done for the steps after it: a server
reached with a key, as a user whose sudo asks no password, goes from `server_login` straight to
`preflight`. Each
step is known done by its `check` (a command and what its output holds, run where `check_where`
says) or by the hub's own setup state (`hub_setup`: the setup steps of `tenancy_service_get`, which
Cloud Admin › Overview › Setup shows).

## What you paste after the install

In a client with no UI, paste this to the person once the install is done: the claim link first, as rule 4
says. Then one numbered line for each `operator` step after `install` whose `when` holds, in the
plan's order: its title, then "open" each of its `create` links, the one thing to do there (the
link's label), and "paste it on" its `paste_on` page on the hub's own address. Mark a line done
when its check says so, and tell the person. For a commercial install on a domain whose DNS is at
Cloudflare it reads, with the links filled in (step `mail_at_install` left out: it comes before the claim):

1. Open your claim link: choose the spare password, then make your account. `<claim_url>`
2. Make a DNS token at your DNS provider: open Cloudflare's Create Token page (DNS Edit and Zone
   Read are filled in; set Zone Resources to `<domain>` only), then paste it on
   `https://<hub>/cloud/settings/providers`.
3. Connect the service that sends your mail: open its credentials page, then type them on
   `https://<hub>/cloud/settings/providers`.
4. Choose who may sign up, on Cloud Admin › Sign-ups (the rule is changed there, and Settings › Flags refuses it):
   `https://<hub>/cloud/signups/waiting#sign-up`.
5. Offer Sign in with Google (optional): open `https://console.developers.google.com/auth/clients`,
   Create Client, Web application, then type its client ID and secret on Cloud Admin › Settings › Sign-in,
   `https://<hub>/admin#sign-in-google`.
6. Offer Sign in with GitHub (optional): open `https://github.com/settings/developers`, OAuth apps,
   New OAuth App, then type its client ID and secret on `https://<hub>/admin#sign-in-github`.
7. Save the plans you sell: `https://<hub>/cloud/revenue/plans`.
8. Connect payments: open `https://dashboard.stripe.com/apikeys`, then type the key on
   Cloud Admin › Revenue › Payments, `https://<hub>/cloud/revenue/payments`.
9. Connect the rest you use, text messages and telemetry (optional): `https://<hub>/cloud/settings/providers`.
10. Submit `hub.<domain>` to the Public Suffix List, once: the links of step `public_suffix_list`.

## The steps

1. **Ask** (`ask`) `edition`, `domain`, `server`, `ssh_user`, `owner_email`, `mail_provider` and,
   for the commercial edition, `github_user`; work out `public_ip`. Repeat them back and wait for a
   yes.
2. **Who I sign in as, then the preflight** (`server_login`, then `sudo_password`, `no_sudo`, or
   `admin_ask`, `admin_make`, `admin_login` and `root_close`, as "Who I sign in as" says; then
   `preflight`, as above). The admin's username and key are asked only when the server says
   `login=root`; repeat them back and wait for the operator's yes, as for step 1.
3. **Registry** (`registry`, commercial only). Send the operator the create link
   (`catalog:sign-in/github#registry-token`: GitHub's New token (classic) page with `read:packages`
   ticked), then ask them to run, in their own terminal,
   `ssh -t <ssh_user>@<server> 'sudo docker login ghcr.io -u <github_user>'` and to paste the token
   at its prompt, not to you. It logs root in, as the installer and the update timer pull as root.
   The check: `docker manifest inspect` of the commercial image, as root, prints `registry=ok`.
4. **Install** (`install`). Copy this repository's `deploy/compose` folder to the server and run, as root, inside it:
   - commercial: `bash install.sh --domain app.<domain> --hosts <domain> --ip <public_ip> --tenancy multi --tenancy-domains hub.<domain> --operators none --owner-email <owner_email> --track ghcr.io/devagotchi/devagotchi-cloud:main`
   - self-hosted: `bash install.sh --domain <domain> --ip <public_ip> --owner-email <owner_email>`
   Show the command first (rule 3). It installs Docker if missing, Postgres, Caddy with
   certificates for every host, a timer that follows each new image and rolls back an unhealthy
   one, and nightly backups. A commercial install starts with sign-ups closed: only someone with an
   invite code (Cloud Admin › Sign-ups › Invites) gets an account until the operator opens them.
   Every customer's space answers at its own address under `hub.<domain>` (`tenancy_domains`) once
   the wildcard `*.hub.<domain>` points at the server (step `dns_fix`), each name with its own
   certificate on its first visit. Its last line is the claim link, `claim_url=<link>`, under what
   you do with it: paste it to the person now (rule 4, step `claim`). Caddy gets each host's
   certificate once its name resolves to the server, trying again on its own until then.
5. **Mail before the claim** (`mail_at_install`, optional): only when the operator may not open
   the claim link within its hour (ADR 0020, amendment point 10). They run, in their own terminal,
   `ssh -t <ssh_user>@<server> 'cd /opt/devagotchi-hub && sudo docker compose exec hub devagotchi
   hub providers connect smtp --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json &&
   sudo docker compose restart hub'` and type the mail account's host, username and password at its
   prompts. It keeps them sealed without trying them (the catalog's SMTP entry is proven by the
   first mail that goes out through it), and the restart puts it in force; the claim link survives
   a restart. Otherwise mail is connected on the Providers page after the claim (step `mail`).
6. **Claim** (`claim`). Paste the claim link to the person now (rule 4), saying in plain words:
   "This link is yours. It works once, for one hour. Open it, choose a password for the hub's
   built-in account, then make your own account." You do nothing on that page. If an hour passes
   first, run `devagotchi hub claim-link --new` on the server and paste the new link. If they
   cannot reach you then, they open the hub's `/claim` page themselves and press "Email me a fresh
   claim link": it goes to `owner_email` and works for one hour, beside any earlier link still live
   (at most three at once); the first one used claims the hub and ends the rest. A hub installed
   before `--owner-email` existed gets it once: run step `install`'s command again with
   `--owner-email <owner_email>` (a re-run keeps everything else). If they lose access later:
   `devagotchi hub owner` on the server prints a one-time link for their own account, and
   `devagotchi hub builtin-password --password-stdin` sets the built-in account's password. The
   check: `claim-link` prints nothing once the hub is claimed.
7. **DNS token** (`dns_token`, when `dns_provider` is in the catalog). Send the operator its create
   link (`catalog:dns/<dns_provider>#create`) and Cloud Admin › Settings › Providers, where they
   paste the token: the page checks it with the provider, keeps it sealed, and shows only its last
   characters. With no browser, the same in their own terminal: `ssh -t <ssh_user>@<server> 'cd
   /opt/devagotchi-hub && sudo docker compose exec hub devagotchi hub providers connect
   <dns_provider> --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json'`, the token
   typed at its prompt, which does not show it.
8. **DNS** (`dns`, then `dns_fix`). Run, as root on the server, `cd /opt/devagotchi-hub && docker
   compose exec -T hub devagotchi hub dns status --state-dir /var/lib/devagotchi --config
   /etc/devagotchi/hub.json` and show the operator each host: `right`, `missing`, or `elsewhere`
   (another address, a CNAME or a proxied record), with what a fix would do; Cloud Admin › Settings
   › DNS shows the same. On their yes, run the same with `dns fix --yes` in place of `dns status`,
   or they press Fix on that page. It creates what is missing and moves what points at another
   address; a host behind a CNAME or a proxied record is left as it is unless the operator names
   it, and then `--replace <host>` is added for each one they name. It touches no other record,
   and each change is on the hub's audit chain. With a provider the hub cannot set yet, or none,
   the operator sets the records `dns status` lists by hand. Then check each name resolves to
   `public_ip` (`dig +short app.<domain>`, and for the commercial service
   `dig +short anything.hub.<domain>`, which the wildcard answers).
9. **Mail** (`mail`). Send the operator the create link of their mail service
   (`catalog:email/<mail_provider>#create`) and Cloud Admin › Settings › Providers, where they type
   its credentials. The hub sends through it from the moment it is saved; the setup guide marks
   mail ready. From then on the claim page can email a fresh claim link to `owner_email`, and says
   so plainly if the mail server refuses it.
10. **Sign-ups, sign-in, plans, payments** (`sign_ups`, `sign_in_google`, `sign_in_github`,
    `plans`, `payments`): each its links, in that order, each marked done by the hub's setup state.
11. **The rest** (`providers`): Cloud Admin › Settings › Providers for text messages and telemetry;
    each provider's own page is its catalog entry's create link. From then on the records are read
    and set again from Cloud Admin (`/api/v1/dns`) or on the server with `dns status` and `dns fix`.
12. **The Public Suffix List** (`public_suffix_list`, commercial only, once; `psl_request`). The operator submits it; you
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
