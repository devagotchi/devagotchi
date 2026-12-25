#!/usr/bin/env bash
# Put the self-hosted hub on this Linux host and keep it on the newest image: Docker if it
# is missing, the stack from compose.yaml, the image pinned by digest, a timer that deploys
# each new image (and rolls back one that is not healthy), a nightly backup, and the folder
# through which the operator steers both from Cloud Admin › Settings › Updates (control/).
#
#   sudo ./install.sh --domain hub.example.com                    # with this stack's Caddy
#   sudo ./install.sh --domain hub.example.com --edge external \
#        --hub-bind 10.0.0.20                                     # behind a proxy you run
#   sudo ./install.sh --domain app.example.com --tenancy multi \
#        --operators email:you@example.com --google --env-file /run/hub.env   # hosted
#   sudo ./install.sh --domain app.example.com --tenancy multi --operators none # hosted,
#        claimed in the browser by whoever installs it (the link this prints at the end)
#   sudo ./install.sh --reset app.example.com --operators none            # start over
#   sudo ./install.sh --domain app.example.com --tenancy multi --hosts example.com
#        # the product on hosts of its own: example.com, app., auth., mcp. and api.; each
#        # customer's space at its own address under hub.example.com
#   sudo ./install.sh --domain hub.example.com --site /srv/my-site        # its own site
#   sudo ./install.sh --site /srv/my-site --site-only                     # a site change
#
# Re-running it is safe: it rewrites .env from the flags you pass, keeps a value you do not
# pass (tenancy, operators, sign-in providers, mail, analytics), keeps the volumes, and
# deploys the image the track points at now. Nothing here is specific to one host or domain.
set -euo pipefail

usage() {
  cat <<'EOF'
install.sh --domain NAME [options]
  --domain NAME        the name people and AI clients reach the hub at (required)
  --public-url URL     when clients use another URL than https://NAME
  --rp-id NAME         the passkeys' relying party: NAME or a parent domain (default NAME;
                       SITE with --hosts)
  --hosts SITE|none    the product's names for its parts (apps/hub/src/engine/config/hosts, ADR 0011):
                       SITE the public site (and www.SITE), NAME the app, auth.SITE sign-in,
                       mcp.SITE where AI apps connect, api.SITE the public API, ops.SITE Cloud
                       Admin. NAME is under SITE. Every part also answers under its path on
                       every name and the server's IP; more names are added in Cloud Admin ›
                       Settings › Domains, and Caddy serves each on demand. `none`: NAME alone.
                       A re-run that omits it keeps what .env has
  --edge caddy|external
                       caddy (default): this stack's Caddy takes ports 80 and 443 for NAME;
                       external: a proxy elsewhere terminates TLS and reaches the hub's port
  --hub-bind ADDR      where the hub's HTTP port is published (default 127.0.0.1)
  --hub-port PORT      that port (default 8787)
  --ip ADDRESS|none    the server's public IPv4 address: every host's DNS record points there,
                       and the hub keeps them at the DNS provider it is given (devagotchi hub
                       dns, deploy/SETUP.md). A re-run that omits it keeps what .env has. Not
                       given and not in .env, it is found when certain (the site's name, else
                       NAME, resolves to exactly one public address of this server's own), else
                       left unset with the reason, and update.sh finds it later the same way
  --ipv6 ADDRESS|none  its public IPv6 address, for an AAAA record beside each A record
  --channel release|main
                       release (default): follow ghcr.io/devagotchi/devagotchi:latest, which
                       moves only when a stable release is published (a tag with no prerelease
                       suffix). main: follow :main, which is ahead of :latest until the next tag
  --tag TAG            pin one release tag (v0.1.0). A prerelease tag does not move :latest
  --track IMAGE        follow this image instead of --channel or --tag
  --dir DIR            where the stack lives (default /opt/devagotchi-hub)
  --source DIR|URL     where compose.yaml and update.sh come from (default: beside this
                       script, else https://raw.githubusercontent.com/<repo>/<ref>/deploy/compose)
  --repo OWNER/NAME    (default devagotchi/devagotchi)
  --ref REF            the git ref those files come from (default: the one the image comes
                       from: the newest release's tag for --channel release, the tag for
                       --tag, main for --channel main; for --track, vX.Y.Z for :X.Y.Z, else
                       main), so compose.yaml always matches the image
  --print-ref          print that ref and exit, installing nothing
  --no-timer           do not install the update and backup timers
The hub's site: its name, copy, colours and pictures (apps/hub/README.md, "The site"):
  --site DIR           check the site directory DIR with the hub image and put it in place
                       (DIR/../site under --dir); the running hub serves it within seconds.
                       A re-run without --site keeps the site in place
  --site-only          with --site: only that, on a hub this script installed (no --domain)
  --no-site            back to the hub's built-in site
A hosted hub, who runs it, and how people sign in (see apps/hub/README.md):
  --tenancy single|multi
                       single on a first install: one owner's hub, claimed in the browser
                       (the link this script prints at the end) when no operator is set;
                       multi: a hosted service, an account for everyone who connects. A re-run that omits this keeps the tenancy
                       already in .env
  --tenancy-domains LIST|none
                       where a hosted hub's spaces get their own addresses, comma separated
                       (tenancy.domains): each space answers at <its-name>.<suffix> the moment it
                       is made (a friendly random name; the owner's own space, their username too).
                       Default for a hosted hub: hub.SITE with --hosts, else hub.NAME. Each needs a
                       wildcard DNS record (*.hub.SITE, which `devagotchi hub dns` sets) and goes
                       on the Public Suffix List (deploy/SETUP.md). A re-run that omits it keeps
                       what .env has; `none` gives the spaces no address of their own
  --operators LIST     who operates it, comma separated: email:ADDRESS or PROVIDER:SUBJECT.
                       `none` clears them: the hub is then claimed in the browser, and
                       whoever claims it runs it (the link this script prints at the end)
  --analytics on|off   a hosted hub counts visits and its accounts' milestones for its
                       operator page (default on)
  --analytics-retention-days N
                       days raw visits are kept before only daily totals remain (default 90)
  --trusted-proxies LIST
                       proxies whose X-Forwarded-For names the client, comma separated
                       (default: private and loopback addresses)
  --google             Sign in with Google: DEVAGOTCHI_GOOGLE_CLIENT_ID and _SECRET
  --github             Sign in with GitHub: DEVAGOTCHI_GITHUB_CLIENT_ID and _SECRET
  --nomen ISSUER       Sign in with Shippin at ISSUER (https://id.example.com), on from
                       this install. The issuer is the one you pass. Turn it off later on
                       /admin, Sign-in. DEVAGOTCHI_NOMEN_CLIENT_ID and, when the app has one, _SECRET
                       Passing --google, --github or --nomen replaces the provider list with
                       the ones named this run. Omitting all three keeps the providers in .env
  --email-from ADDRESS sign-in links by email from ADDRESS: DEVAGOTCHI_SMTP_URL
                       (smtps://user@host:465 or smtp://user@host:587) and DEVAGOTCHI_SMTP_PASSWORD
  --owner-email ADDRESS
                       the email address of whoever installs it (ADR 0020): while nobody has
                       claimed the hub, its claim page emails a fresh claim link there, and
                       only there, when someone asks (it needs mail: --email-from, or the
                       email provider in use). `none` clears it. A re-run that omits it keeps
                       what .env has
  --reset DOMAIN        start this hub over: back it up (backup.sh, kept in backups/), then
                       delete its data (Postgres, its state, ClickHouse) and install fresh,
                       unclaimed. DOMAIN must be this hub's own, typed as a confirmation. Its
                       TLS certificates are kept. Everything else on it is gone
  --env-file FILE      read those variables from FILE (KEY=VALUE lines, as the secret store
                       writes them) rather than from this command's environment; a re-run
                       keeps the values .env already has for any it is not given
EOF
}

domain="" public_url="" rp_id="" edge=caddy hub_bind=127.0.0.1 hub_port=8787
track="" channel="" tag="" dir=/opt/devagotchi-hub source=""
repo=devagotchi/devagotchi ref="" print_ref=false timer=true site="" site_only=false no_site=false
tenancy="" operators="" proxies="" google=false github=false nomen="" email_from="" env_file=""
owner_email="" owner_email_set=false
reset="" image_flag=false
analytics="" analytics_days=""
tenancy_set=false operators_set=false analytics_set=false analytics_days_set=false
hosts="" hosts_set=false
tenancy_domains="" tenancy_domains_set=false
ipv4="" ipv4_set=false ipv6="" ipv6_set=false
proxies_set=false sign_in_set=false email_set=false
while [[ $# -gt 0 ]]; do
  case "$1" in
    --domain) domain="$2"; shift 2 ;;
    --public-url) public_url="$2"; shift 2 ;;
    --rp-id) rp_id="$2"; shift 2 ;;
    --hosts) hosts="$2"; [[ "$hosts" == none ]] && hosts=""; hosts_set=true; shift 2 ;;
    --edge) edge="$2"; shift 2 ;;
    --hub-bind) hub_bind="$2"; shift 2 ;;
    --hub-port) hub_port="$2"; shift 2 ;;
    --ip) ipv4="$2"; [[ "$ipv4" == none ]] && ipv4=""; ipv4_set=true; shift 2 ;;
    --ipv6) ipv6="$2"; [[ "$ipv6" == none ]] && ipv6=""; ipv6_set=true; shift 2 ;;
    --track) track="$2"; image_flag=true; shift 2 ;;
    --channel) channel="$2"; image_flag=true; shift 2 ;;
    --tag) tag="$2"; image_flag=true; shift 2 ;;
    --dir) dir="$2"; shift 2 ;;
    --source) source="$2"; shift 2 ;;
    --repo) repo="$2"; shift 2 ;;
    --ref) ref="$2"; shift 2 ;;
    --print-ref) print_ref=true; shift ;;
    --no-timer) timer=false; shift ;;
    --site) site="$2"; shift 2 ;;
    --site-only) site_only=true; shift ;;
    --no-site) no_site=true; shift ;;
    --tenancy) tenancy="$2"; tenancy_set=true; shift 2 ;;
    --tenancy-domains) tenancy_domains="$2"; [[ "$tenancy_domains" == none ]] && tenancy_domains=""; tenancy_domains_set=true; shift 2 ;;
    --operators) operators="$2"; [[ "$operators" == none ]] && operators=""; operators_set=true; shift 2 ;;
    --reset) reset="$2"; shift 2 ;;
    --analytics) analytics="$2"; analytics_set=true; shift 2 ;;
    --analytics-retention-days) analytics_days="$2"; analytics_days_set=true; shift 2 ;;
    --trusted-proxies) proxies="$2"; proxies_set=true; shift 2 ;;
    --google) google=true; sign_in_set=true; shift ;;
    --github) github=true; sign_in_set=true; shift ;;
    --nomen) nomen="$2"; sign_in_set=true; shift 2 ;;
    --email-from) email_from="$2"; email_set=true; shift 2 ;;
    --owner-email) owner_email="$2"; [[ "$owner_email" == none ]] && owner_email=""; owner_email_set=true; shift 2 ;;
    --env-file) env_file="$2"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "install.sh: unknown option $1" >&2; usage >&2; exit 2 ;;
  esac
done
say() { printf '==> %s\n' "$*"; }
die() { printf 'install.sh: %s\n' "$*" >&2; exit 1; }
if [[ -n "$site" ]]; then
  [[ -d "$site" && -f "$site/site.json" ]] || die "--site $site is not a site directory (it has no site.json)"
  site="$(cd "$site" && pwd -P)"
fi
[[ -z "$analytics" || "$analytics" == on || "$analytics" == off ]] || die "--analytics is on or off"
[[ -z "$analytics_days" || "$analytics_days" =~ ^[0-9]+$ ]] || die "--analytics-retention-days is a number of days"
$no_site && [[ -n "$site" ]] && die "--site and --no-site, not both"
# The image this hub follows. release is :latest (stable tags only). main is the moving
# development image. A tag pins one release, including a prerelease. --track names an image.
image_base=ghcr.io/devagotchi/devagotchi
# A re-run that names no image keeps the one this hub already follows (its .env), so running it
# again, or starting over, never moves a hub onto another image (a hosted hub follows the cloud
# edition's).
if [[ -z "$track" && -z "$tag" && -z "$channel" && -f "$dir/.env" ]]; then
  track=$(sed -n "s/^DEVAGOTCHI_TRACK=//p" "$dir/.env" | tail -1 | tr -d "'\"")
fi
if [[ -z "$track" ]]; then
  if [[ -n "$tag" ]]; then
    [[ -z "$channel" ]] || die "--tag replaces --channel"
    ver="${tag#v}"
    [[ "$ver" =~ ^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$ ]] || die "--tag is a release tag such as v0.1.0"
    track="${image_base}:${ver}"
    channel=tag
  else
    case "${channel:-release}" in
      release) track="${image_base}:latest"; channel=release ;;
      main) track="${image_base}:main"; channel=main ;;
      *) die "--channel is release or main" ;;
    esac
  fi
else
  [[ -z "$channel" && -z "$tag" ]] || die "--track replaces --channel and --tag"
  channel=track
fi
# The git ref whose deploy files go with that image (--ref wins): the newest release's tag for
# the release channel, the tag itself for --tag, main for the main channel; for --track,
# vX.Y.Z when its tag is X.Y.Z (a release), main otherwise. DEVAGOTCHI_GITHUB_API points the
# release lookup elsewhere (the deploy-script tests serve it locally).
deploy_ref() {
  [[ -n "$ref" ]] && { printf '%s' "$ref"; return; }
  local image_tag found
  case "$channel" in
    tag) printf '%s' "$tag" ;;
    main) printf main ;;
    release)
      found=$(curl -fsSL -m 30 "${DEVAGOTCHI_GITHUB_API:-https://api.github.com}/repos/$repo/releases/latest" \
        | sed -n 's/^ *"tag_name": *"\([^"]*\)".*/\1/p' | head -1)
      [[ -n "$found" ]] || die "could not find the newest release of $repo: pass --ref, --tag or --channel main"
      printf '%s' "$found" ;;
    track)
      image_tag="${track##*/}"
      [[ "$image_tag" == *:* ]] && image_tag="${image_tag##*:}" || image_tag=latest
      if [[ "$image_tag" =~ ^[0-9]+\.[0-9]+\.[0-9]+ ]]; then printf 'v%s' "$image_tag"; else printf main; fi ;;
  esac
}
if $print_ref; then
  deploy_ref
  echo
  exit 0
fi
if $site_only; then
  [[ -n "$site" ]] || die "--site-only needs --site DIR"
  [[ $EUID -eq 0 ]] || die "run it as root"
  [[ -f "$dir/.env" && -f "$dir/compose.yaml" ]] || die "no hub installed in $dir: run install.sh with --domain first"
fi

# The site: copied beside the live one, readable by the hub's unprivileged user, checked
# there with the hub image (a bad one never reaches the hub), then put in place under --dir.
# The live directory is changed in place, never replaced: the hub's container holds it by a
# bind mount, which would keep the old one.
place_site() {
  local image="$1" live="$dir/site" stage="$dir/site.new" checked
  docker image inspect "$image" >/dev/null 2>&1 || docker pull -q "$image" >/dev/null \
    || die "could not pull $image to check the site"
  rm -rf "$stage"
  install -d -m 0755 "$stage"
  cp -R "$site/." "$stage/"
  chmod -R u=rwX,go=rX "$stage"
  checked=$(docker run --rm --network none -v "$stage:/site:ro" "$image" hub check-site /site 2>&1) || {
    printf '%s\n' "$checked" >&2
    rm -rf "$stage"
    die "--site $site does not check out (above); the hub keeps the site it has"
  }
  install -d -m 0755 "$live"
  find "$live" -mindepth 1 -delete
  cp -R "$stage/." "$live/"
  rm -rf "$stage"
  say "${checked%: /site}: $live"
}
if $site_only; then
  place_site "$(sed -n 's/^DEVAGOTCHI_IMAGE=//p' "$dir/.env" | tail -1)"
  if ! grep -q "^DEVAGOTCHI_SITE_DIR=$dir/site\$" "$dir/.env"; then
    # The hub did not serve a site of its own yet: name it, and start the hub with it.
    sed -i '/^DEVAGOTCHI_SITE_DIR=/d' "$dir/.env"
    printf 'DEVAGOTCHI_SITE_DIR=%s\n' "$dir/site" >> "$dir/.env"
    (cd "$dir" && docker compose up -d --wait --wait-timeout 180 hub) || die "the hub did not come up with the site; see: cd $dir && docker compose logs hub"
  fi
  say "done: the hub serves the site from $dir/site (it follows the directory; no restart needed)"
  exit 0
fi
# Starting over names the hub, and a re-run keeps the domain it has.
[[ -z "$domain" && -n "$reset" ]] && domain="$reset"
[[ -z "$domain" && -f "$dir/.env" ]] && domain=$(sed -n "s/^DEVAGOTCHI_DOMAIN=//p" "$dir/.env" | tail -1 | tr -d "'\"")
[[ -n "$domain" ]] || { usage >&2; exit 2; }
[[ "$domain" =~ ^[A-Za-z0-9.-]+$ ]] || die "--domain $domain is not a host name"
# The server's IP is always served on a site of its own (ADR 0011, compose.yaml's Caddyfile), so
# the app's name is a name: an IP here would be the same site twice and Caddy would not start.
[[ ! "$domain" =~ ^[0-9.]+$ ]] || die "--domain $domain is an IP address: the server's IP is served on its own; give the app's domain name (localhost for a stack on this machine)"
[[ "$edge" == caddy || "$edge" == external ]] || die "--edge is caddy or external"
[[ "$hub_port" =~ ^[0-9]+$ ]] || die "--hub-port is a number"
[[ $EUID -eq 0 ]] || die "run it as root (it installs Docker and systemd units)"
domain="${domain,,}"; rp_id="${rp_id,,}"
public_url="${public_url:-https://$domain}"
# update.sh beside this script holds the one definition of the product's hosts and of how the
# server's public address is found, which update.sh's runs use too.
defs="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/update.sh"
[[ -f "$defs" ]] || die "update.sh is not beside install.sh (it holds the hosts' and the address's definitions)"
# The product's hosts: a re-run keeps them unless --hosts names others (or none).
if ! $hosts_set && [[ -f "$dir/.env" ]]; then
  hosts=$(sed -n "s/^DEVAGOTCHI_HOSTS_SITE=//p" "$dir/.env" | tail -1 | tr -d "'\"")
fi
hosts="${hosts,,}"
if [[ -n "$hosts" ]]; then
  [[ "$hosts" =~ ^[a-z0-9-]+(\.[a-z0-9-]+)+$ ]] || die "--hosts $hosts is a domain name like example.com"
  [[ "$domain" == *".$hosts" ]] || die "--hosts $hosts: the app's name $domain is under it (app.$hosts)"
  for part in auth mcp api ops; do
    [[ "$domain" != "$part.$hosts" ]] || die "--hosts $hosts: $part.$hosts is $part's, not the app's"
  done
  [[ -z "$rp_id" || "$rp_id" == "$hosts" ]] || die "--rp-id $rp_id: with --hosts, passkeys belong to $hosts"
  rp_id="$hosts"
  # The hub's names for its parts (ADR 0011): every part answers under its path on every name
  # and the server's address too; ops. opens Cloud Admin. Their one definition is update.sh's.
  # shellcheck disable=SC2016 # expanded by the inner shell
  hub_hosts=$(bash -c '. "$1" && site_hub_hosts "$2"' _ "$defs" "$hosts")
  mcp_url="https://mcp.$hosts/mcp"
  auth_url="https://auth.$hosts"
  ops_url="https://ops.$hosts"
else
  hub_hosts=null
  mcp_url="$public_url/mcp"
  auth_url="$public_url"
  ops_url="$public_url"
fi
rp_id="${rp_id:-$domain}"
[[ -z "$tenancy" || "$tenancy" == single || "$tenancy" == multi ]] || die "--tenancy is single or multi"
[[ "$operators" =~ ^[A-Za-z0-9@._+:,-]*$ ]] || die "--operators is email:ADDRESS or PROVIDER:SUBJECT, comma separated"
[[ "$proxies" =~ ^[0-9A-Fa-f.:/,]*$ ]] || die "--trusted-proxies is IP addresses or CIDR ranges, comma separated"
[[ -z "$nomen" || "$nomen" =~ ^https://[A-Za-z0-9.:/-]+$ ]] || die "--nomen is that issuer's https URL"
[[ -z "$email_from" || ( "$email_from" == *@* && "$email_from" != *[\'\"]* ) ]] \
  || die "--email-from is an address (Name <address> works too)"
[[ -z "$owner_email" || "$owner_email" =~ ^[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$ ]] \
  || die "--owner-email is one email address, such as you@example.com"
[[ -z "$env_file" || -f "$env_file" ]] || die "--env-file $env_file is not a file"

# Docker Engine and the Compose plugin, from Docker's own repository when missing: the
# distributions' packages lag behind what compose.yaml needs (Compose 2.23+).
if ! docker compose version >/dev/null 2>&1; then
  say "installing Docker Engine and the Compose plugin"
  . /etc/os-release
  case "${ID:-}" in debian|ubuntu) ;; *) die "no Docker here and no installer for ${ID:-this OS}: install Docker Engine with Compose 2.23+ and re-run" ;; esac
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -q
  apt-get install -yq ca-certificates curl
  install -m 0755 -d /etc/apt/keyrings
  curl -fsSL "https://download.docker.com/linux/$ID/gpg" -o /etc/apt/keyrings/docker.asc
  chmod a+r /etc/apt/keyrings/docker.asc
  echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/$ID ${VERSION_CODENAME} stable" \
    > /etc/apt/sources.list.d/docker.list
  apt-get update -q
  apt-get install -yq docker-ce docker-ce-cli containerd.io docker-compose-plugin
  systemctl enable --now docker
fi
docker info >/dev/null 2>&1 || die "Docker is installed but not running: $(docker info 2>&1 | tail -1)"
command -v curl >/dev/null || { apt-get update -q && apt-get install -yq curl; }
# jq: update.sh reads the operator's wishes and writes its status for Cloud Admin with it.
if ! command -v jq >/dev/null; then
  if command -v apt-get >/dev/null; then apt-get update -q && apt-get install -yq jq
  else say "no jq here and no apt-get to install it: install jq, or Cloud Admin › Settings › Updates hears nothing from this hub's updater"; fi
fi

# The stack's files: from beside this script (a checkout, or what an orchestrator copied
# in), or fetched from the repository at one ref.
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=env.sh
. "$here/env.sh"
if [[ -z "$source" ]]; then
  if [[ -f "$here/compose.yaml" && -f "$here/update.sh" ]]; then source="$here"
  else source="https://raw.githubusercontent.com/$repo/$(deploy_ref)/deploy/compose"; fi
fi
install -d -m 0755 "$dir"
for file in compose.yaml update.sh backup.sh; do
  if [[ "$source" == https://* ]]; then
    curl -fsSL "$source/$file" -o "$dir/$file.new"
  else
    cp "$source/$file" "$dir/$file.new"
  fi
  mv "$dir/$file.new" "$dir/$file"
done
chmod 0755 "$dir/update.sh" "$dir/backup.sh"
# The folder the hub and its updater share (Cloud Admin › Settings › Updates; update.sh says
# what is in it), the hub's /var/lib/devagotchi-updates. The hub's user (nonroot, uid 65532)
# owns it, and nobody else reads it. A re-run keeps it, and the operator's wish in it. Made
# by update.sh's own definition (the one its runs mend it with), before compose mounts it.
# The update.sh of a release from before it has none (its compose.yaml mounts no folder):
# the first newer one an update brings makes the folder and the path unit itself.
handshake_files() { grep -q '^ensure_control()' "$dir/update.sh"; }
if handshake_files; then
  # shellcheck disable=SC2016 # expanded by the inner shell
  bash -c '. "$1" && control="$2" && ensure_control' _ "$dir/update.sh" "$dir/control" \
    || die "$dir/control is not a folder the hub's user can own (above)"
fi

# Postgres sized for this box: a quarter of RAM for shared buffers, three quarters as the
# planner's cache estimate.
mem_mb=$(( $(awk '/^MemTotal:/ {print $2}' /proc/meminfo) / 1024 ))
shared=$(( mem_mb / 4 )); [[ $shared -lt 128 ]] && shared=128
cache=$(( mem_mb * 3 / 4 ))

# .env: rewritten from the flags each run; the image stays pinned to the digest that runs.
pinned=""
[[ -f "$dir/.env" ]] && pinned=$(sed -n 's/^DEVAGOTCHI_IMAGE=//p' "$dir/.env" | tail -1)
# The site: --site puts one in place, --no-site goes back to the built-in one, neither keeps
# what .env named.
site_dir=""
[[ -f "$dir/.env" ]] && site_dir=$(sed -n 's/^DEVAGOTCHI_SITE_DIR=//p' "$dir/.env" | tail -1)
if [[ -n "$site" ]]; then
  place_site "${pinned:-$track}"
  site_dir="$dir/site"
fi
$no_site && site_dir=""

# Sign-in secrets and optional board/issue config: from --env-file, else this command's environment,
# else what .env already holds (a re-run). Never printed; written single-quoted to .env (0600).
secret_names=(DEVAGOTCHI_GOOGLE_CLIENT_ID DEVAGOTCHI_GOOGLE_CLIENT_SECRET DEVAGOTCHI_GITHUB_CLIENT_ID
  DEVAGOTCHI_GITHUB_CLIENT_SECRET DEVAGOTCHI_NOMEN_CLIENT_ID DEVAGOTCHI_NOMEN_CLIENT_SECRET
  DEVAGOTCHI_SMTP_URL DEVAGOTCHI_SMTP_PASSWORD DEVAGOTCHI_GITHUB_WEBHOOK_SECRET
  DEVAGOTCHI_HUB_BOARDS DEVAGOTCHI_HUB_GRANTS DEVAGOTCHI_GITHUB_REPOSITORIES
  DEVAGOTCHI_CLICKHOUSE_PASSWORD DEVAGOTCHI_HUB_SIGNAL_SINKS DEVAGOTCHI_SIGNAL_TOKEN
  DEVAGOTCHI_SIGNAL_SECRET)
declare -A secret=()
from_file() { [[ -n "$env_file" ]] && sed -n "s/^\(export \)\{0,1\}$1=//p" "$env_file" | tail -1 | unquote; }
from_dotenv() { [[ -f "$dir/.env" ]] && sed -n "s/^$1=//p" "$dir/.env" | tail -1 | unquote; }
for name in "${secret_names[@]}"; do
  value=$(from_file "$name" || true)
  [[ -n "$value" ]] || value="${!name:-}"
  [[ -n "$value" ]] || value=$(from_dotenv "$name" || true)
  [[ "$value" != *"'"* && "$value" != *$'\n'* ]] || die "$name has a quote or a newline, which .env cannot hold"
  secret[$name]="$value"
done
# The stack's ClickHouse password: made once, kept in .env from then on.
[[ -n "${secret[DEVAGOTCHI_CLICKHOUSE_PASSWORD]}" ]] \
  || secret[DEVAGOTCHI_CLICKHOUSE_PASSWORD]=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
need() { [[ -n "${secret[$1]}" ]] || die "$2 needs $1 (in the environment or --env-file)"; }
providers=()
if $google; then
  need DEVAGOTCHI_GOOGLE_CLIENT_ID --google; need DEVAGOTCHI_GOOGLE_CLIENT_SECRET --google
  providers+=('{"kind":"google","client_id_env":"DEVAGOTCHI_GOOGLE_CLIENT_ID","client_secret_env":"DEVAGOTCHI_GOOGLE_CLIENT_SECRET"}')
fi
if $github; then
  need DEVAGOTCHI_GITHUB_CLIENT_ID --github; need DEVAGOTCHI_GITHUB_CLIENT_SECRET --github
  providers+=('{"kind":"github","client_id_env":"DEVAGOTCHI_GITHUB_CLIENT_ID","client_secret_env":"DEVAGOTCHI_GITHUB_CLIENT_SECRET"}')
fi
if [[ -n "$nomen" ]]; then
  need DEVAGOTCHI_NOMEN_CLIENT_ID --nomen
  nomen_secret=""
  [[ -n "${secret[DEVAGOTCHI_NOMEN_CLIENT_SECRET]}" ]] && nomen_secret=',"client_secret_env":"DEVAGOTCHI_NOMEN_CLIENT_SECRET"'
  providers+=("{\"kind\":\"oidc\",\"name\":\"nomen\",\"label\":\"Shippin\",\"issuer\":\"${nomen%/}\",\"client_id_env\":\"DEVAGOTCHI_NOMEN_CLIENT_ID\"$nomen_secret}")
fi
email=null
if [[ -n "$email_from" ]]; then
  need DEVAGOTCHI_SMTP_URL --email-from
  password=""
  [[ -n "${secret[DEVAGOTCHI_SMTP_PASSWORD]}" ]] && password=',"password_env":"DEVAGOTCHI_SMTP_PASSWORD"'
  email="{\"smtp_url_env\":\"DEVAGOTCHI_SMTP_URL\"$password,\"from\":\"$email_from\"}"
fi
json_list() { local IFS=,; printf '[%s]' "$*"; }
# Flags this run did not pass keep what .env already says. A first install has no .env,
# so tenancy falls through to single and the provider list to empty.
tenancy=$(keep_env DEVAGOTCHI_HUB_TENANCY "$tenancy" "$tenancy_set" "$dir/.env")
[[ -n "$tenancy" ]] || tenancy=single
[[ "$tenancy" == single || "$tenancy" == multi ]] || die "tenancy is single or multi (from --tenancy or the existing .env)"
# The suffixes a hosted hub's spaces get their addresses under (--tenancy-domains, the hub's
# tenancy.domains): hub.<the install's domain> unless told otherwise, the site's with --hosts. A
# re-run keeps what .env has, an empty line included (--tenancy-domains none). A one-owner hub's
# space is the hub itself, so it gets no default.
if ! $tenancy_domains_set; then
  if [[ -f "$dir/.env" ]] && grep -q '^DEVAGOTCHI_HUB_TENANCY_DOMAINS=' "$dir/.env"; then
    tenancy_domains=$(sed -n 's/^DEVAGOTCHI_HUB_TENANCY_DOMAINS=//p' "$dir/.env" | tail -1 | tr -d "'\"")
  elif [[ "$tenancy" == multi ]]; then
    tenancy_domains="hub.${hosts:-$domain}"
  fi
fi
tenancy_domains="${tenancy_domains,,}"
[[ -z "$tenancy_domains" || "$tenancy_domains" =~ ^[a-z0-9-]+(\.[a-z0-9-]+)+(,[a-z0-9-]+(\.[a-z0-9-]+)+)*$ ]] \
  || die "--tenancy-domains is a comma-separated list of domain names, like hub.example.com"
operators=$(keep_env DEVAGOTCHI_HUB_OPERATORS "$operators" "$operators_set" "$dir/.env")
[[ "$operators" =~ ^[A-Za-z0-9@._+:,-]*$ ]] || die "--operators is email:ADDRESS or PROVIDER:SUBJECT, comma separated"
analytics=$(keep_env DEVAGOTCHI_HUB_ANALYTICS "$analytics" "$analytics_set" "$dir/.env")
# The owner's address (--owner-email): where the claim page emails a fresh claim link.
owner_email=$(keep_env DEVAGOTCHI_HUB_OWNER_EMAIL "$owner_email" "$owner_email_set" "$dir/.env")
[[ -z "$owner_email" || "$owner_email" =~ ^[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)+$ ]] \
  || die "DEVAGOTCHI_HUB_OWNER_EMAIL in .env is one email address"
[[ -z "$analytics" || "$analytics" == on || "$analytics" == off ]] || die "--analytics is on or off"
analytics_days=$(keep_env DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS "$analytics_days" "$analytics_days_set" "$dir/.env")
[[ -z "$analytics_days" || "$analytics_days" =~ ^[0-9]+$ ]] || die "--analytics-retention-days is a number of days"
# The server's public address (--ip, --ipv6): where the hub keeps its hosts' DNS records pointing.
# The hub checks each again when it starts (apps/hub/src/deployment/dns), and refuses to start on one that is not.
# In .env, no DEVAGOTCHI_HUB_PUBLIC_IPV4 line means never set (update.sh's runs then find it once
# it is certain), an empty one cleared (--ip none). Without --ip a re-run keeps what .env has; a
# first install, or a stack from before the setting, gets the address update.sh's definition
# finds when it is certain, or no line and the reason.
ipv4_line=true
if ! $ipv4_set && ! { [[ -f "$dir/.env" ]] && grep -q '^DEVAGOTCHI_HUB_PUBLIC_IPV4=' "$dir/.env"; }; then
  # shellcheck disable=SC2016 # expanded by the inner shell
  if found=$(bash -c '. "$1" && derive_public_ipv4 "$2"' _ "$defs" "${hosts:-$domain}"); then
    ipv4="$found" ipv4_set=true
    say "this server's public address is $ipv4 (${hosts:-$domain} resolves to it, and it is this server's own); --ip names another"
  else
    ipv4_line=false
    say "no public address is set, and it is left so: $found"
  fi
fi
ipv4=$(keep_env DEVAGOTCHI_HUB_PUBLIC_IPV4 "$ipv4" "$ipv4_set" "$dir/.env")
[[ -z "$ipv4" || "$ipv4" =~ ^[0-9]{1,3}(\.[0-9]{1,3}){3}$ ]] || die "--ip is the server's public IPv4 address, like 203.0.113.7"
ipv6=$(keep_env DEVAGOTCHI_HUB_PUBLIC_IPV6 "$ipv6" "$ipv6_set" "$dir/.env")
[[ -z "$ipv6" || ( "$ipv6" == *:* && "$ipv6" =~ ^[0-9A-Fa-f:.]+$ ) ]] || die "--ipv6 is the server's public IPv6 address, like 2001:db8::7"
# Telemetry has no flag: a deploy that set these in .env by hand keeps them (docs/telemetry.md).
# Postgres's image: pgvector's, 19 for a new stack, the major it was installed with otherwise,
# moved to pgvector's when it was a stock image (env.sh, update.sh's postgres_image_for).
prior_postgres=$(keep_env DEVAGOTCHI_POSTGRES_IMAGE "" false "$dir/.env")
postgres_image=$(postgres_image "$dir/.env" "$reset")
telemetry=$(keep_env DEVAGOTCHI_TELEMETRY "" false "$dir/.env")
telemetry_endpoint=$(keep_env DEVAGOTCHI_TELEMETRY_ENDPOINT "" false "$dir/.env")
telemetry_receive=$(keep_env DEVAGOTCHI_TELEMETRY_RECEIVE "" false "$dir/.env")
[[ -z "$telemetry" || "$telemetry" == on || "$telemetry" == off ]] || die "DEVAGOTCHI_TELEMETRY in .env is on or off"
[[ -z "$telemetry_receive" || "$telemetry_receive" == on || "$telemetry_receive" == off ]] || die "DEVAGOTCHI_TELEMETRY_RECEIVE in .env is on or off"
[[ "$telemetry_endpoint" =~ ^[A-Za-z0-9:/._-]*$ ]] || die "DEVAGOTCHI_TELEMETRY_ENDPOINT in .env is a URL"
if $sign_in_set; then
  providers_json=$(json_list "${providers[@]}")
else
  providers_json=$(keep_env DEVAGOTCHI_HUB_PROVIDERS '[]' false "$dir/.env")
fi
[[ "$providers_json" != *"'"* ]] || die "a sign-in provider value has a quote, which .env cannot hold"
if ! $email_set; then
  email=$(keep_env DEVAGOTCHI_HUB_EMAIL null false "$dir/.env")
fi
kept_proxies=""
if ! $proxies_set; then
  kept_proxies=$(keep_env DEVAGOTCHI_HUB_TRUSTED_PROXIES "" false "$dir/.env")
fi
proxy_list=()
IFS=, read -ra given <<<"$proxies"
for proxy in "${given[@]}"; do [[ -n "$proxy" ]] && proxy_list+=("\"$proxy\""); done
umask 077
cat > "$dir/.env.new" <<EOF
# Written by install.sh; re-run it to change these. update.sh moves DEVAGOTCHI_IMAGE, and
# DEVAGOTCHI_TRACK and DEVAGOTCHI_CHANNEL to the channel the operator picks in Cloud Admin.
DEVAGOTCHI_DOMAIN=$domain
DEVAGOTCHI_PUBLIC_URL=$public_url
DEVAGOTCHI_RP_ID=$rp_id
# The product's hosts (--hosts): the site's domain, and the hub's names for its parts, where
# its list of names starts (Cloud Admin › Settings › Domains; Caddy serves every name on demand).
DEVAGOTCHI_HOSTS_SITE=$hosts
DEVAGOTCHI_HUB_HOSTS='$hub_hosts'
# The server's public address (--ip, --ipv6): every host's DNS record points there (devagotchi hub dns).
# DEVAGOTCHI_HUB_PUBLIC_IPV4 is below when given, found or cleared; no line, never set yet.
DEVAGOTCHI_HUB_PUBLIC_IPV6=$ipv6
DEVAGOTCHI_HUB_BIND=$hub_bind
DEVAGOTCHI_HUB_PORT=$hub_port
DEVAGOTCHI_CHANNEL=$channel
DEVAGOTCHI_TRACK=$track
DEVAGOTCHI_EDGE=$edge
# Postgres's image: 19 for a new stack, the one it was installed with otherwise (above).
DEVAGOTCHI_POSTGRES_IMAGE=$postgres_image
DEVAGOTCHI_PG_SHARED_BUFFERS=${shared}MB
DEVAGOTCHI_PG_EFFECTIVE_CACHE_SIZE=${cache}MB
DEVAGOTCHI_IMAGE=${pinned:-$track}
# The hub: one owner's or hosted, its operators, its sign-ins (install.sh's flags).
DEVAGOTCHI_HUB_TENANCY=$tenancy
# Who may sign up on a hosted hub until its operator chooses in Cloud Admin › Sign-ups (the flag
# tenancy.sign_up): invite_only, so only an invite code makes an account (ADR 0020). Kept once as
# the flag's rule; the operator's choice wins.
DEVAGOTCHI_HUB_SIGN_UP_START=$( [[ "$tenancy" == multi ]] && echo invite_only )
DEVAGOTCHI_HUB_OPERATORS=$operators
# Whoever installed it (--owner-email): the only address the claim page emails a fresh claim link
# to, while nobody has claimed the hub (ADR 0020). Cloud Admin › Settings › Service shows it.
DEVAGOTCHI_HUB_OWNER_EMAIL=$owner_email
DEVAGOTCHI_HUB_ANALYTICS=$analytics
DEVAGOTCHI_HUB_ANALYTICS_RETENTION_DAYS=$analytics_days
# The daily telemetry report (docs/telemetry.md): empty is on, to the project's hub.
DEVAGOTCHI_TELEMETRY=$telemetry
DEVAGOTCHI_TELEMETRY_ENDPOINT=$telemetry_endpoint
DEVAGOTCHI_TELEMETRY_RECEIVE=$telemetry_receive
DEVAGOTCHI_HUB_PROVIDERS='$providers_json'
DEVAGOTCHI_HUB_EMAIL='$email'
# The hub's site directory (install.sh --site); empty: its built-in site.
DEVAGOTCHI_SITE_DIR=$site_dir
EOF
if $ipv4_line; then printf 'DEVAGOTCHI_HUB_PUBLIC_IPV4=%s\n' "$ipv4" >> "$dir/.env.new"; fi
# Where a hosted hub's spaces get their own addresses (--tenancy-domains): written for a hosted
# hub, an empty line meaning none; on a one-owner hub only when one was given.
if [[ "$tenancy" == multi || -n "$tenancy_domains" ]]; then
  printf '# Where each space answers, <its-name>.<suffix> (--tenancy-domains; the DNS screen keeps the wildcard).\nDEVAGOTCHI_HUB_TENANCY_DOMAINS=%s\n' "$tenancy_domains" >> "$dir/.env.new"
fi
if $proxies_set; then
  if [[ ${#proxy_list[@]} -gt 0 ]]; then
    printf "DEVAGOTCHI_HUB_TRUSTED_PROXIES='%s'\n" "$(json_list "${proxy_list[@]}")" >> "$dir/.env.new"
  fi
elif [[ -n "$kept_proxies" ]]; then
  printf "DEVAGOTCHI_HUB_TRUSTED_PROXIES='%s'\n" "$kept_proxies" >> "$dir/.env.new"
fi
for name in "${secret_names[@]}"; do
  if [[ -n "${secret[$name]}" ]]; then printf "%s='%s'\n" "$name" "${secret[$name]}" >> "$dir/.env.new"; fi
done
mv "$dir/.env.new" "$dir/.env"
umask 022

# Starting over (--reset): a last backup, then this hub's data volumes gone, so it comes up
# fresh and unclaimed. The TLS certificates (caddy-data) stay, so starting over again and again
# never runs into the certificate authority's limits.
if [[ -n "$reset" ]]; then
  [[ "$reset" == "$domain" ]] || die "--reset names the hub to start over, as a confirmation: --reset $domain"
  if [[ -f "$dir/.env" ]] && (cd "$dir" && docker compose ps --quiet postgres 2>/dev/null | grep -q .); then
    say "starting $domain over: a last backup first"
    DEVAGOTCHI_DIR="$dir" "$dir/backup.sh" || die "the last backup failed, so nothing was deleted; see backup.sh's output"
  fi
  project=$(cd "$dir" && docker compose config 2>/dev/null | sed -n 's/^name: //p' | head -1)
  [[ -n "$project" ]] || die "could not read this stack's name in $dir"
  (cd "$dir" && docker compose down --remove-orphans) || die "could not stop the stack in $dir"
  for volume in postgres-data postgres-socket hub-state clickhouse-data; do
    docker volume rm "${project}_${volume}" >/dev/null 2>&1 && say "deleted ${project}_${volume}"
  done
fi

# Postgres moving to the pgvector image of its own major (POA&M 319): the same PostgreSQL and
# data with the extension's files added, made again below, and the hub adds pgvector to its
# database as it starts. Said, with a backup first, on a stack whose Postgres runs.
if [[ -z "$reset" && -n "$prior_postgres" && "$prior_postgres" != "$postgres_image" ]] \
    && (cd "$dir" && docker compose ps --quiet postgres 2>/dev/null | grep -q .); then
  say "Postgres moves to $postgres_image (was $prior_postgres): pgvector added, the same PostgreSQL and data; a backup first"
  DEVAGOTCHI_DIR="$dir" "$dir/backup.sh" || die "the backup before moving Postgres failed, so it was not moved; see backup.sh's output"
fi

# First start (or a re-run): the stack up, then update.sh pins the track's digest and
# deploys it, health-checked, exactly as the timer will every few minutes.
services=(postgres hub); [[ "$edge" == caddy ]] && services+=(caddy)
# Behind an external edge, a Caddy an earlier run started here would only hold ports 80/443.
[[ "$edge" == external ]] && (cd "$dir" && docker compose rm -sf caddy >/dev/null 2>&1 || true)
say "starting ${services[*]} in $dir"
# ClickHouse is the statistics: started, never waited for. The boards work without it.
(cd "$dir" && docker compose up -d --pull missing clickhouse) \
  || say "ClickHouse did not start; the hub's events wait in Postgres: cd $dir && docker compose logs clickhouse"
rerun=false
[[ -n "$(cd "$dir" && docker compose ps -q hub 2>/dev/null)" ]] && rerun=true
(cd "$dir" && docker compose up -d --pull missing --wait --wait-timeout 180 "${services[@]}")
# A re-run's .env reaches the hub and Caddy only when they are made again: their configs come
# from it through compose's `configs`, which a running container keeps (update.sh's
# up_recreated does the same when it mends the hosts). Postgres is left running.
if $rerun; then
  say "making ${services[*]:1} again from this run's .env"
  (cd "$dir" && docker compose up -d --wait --wait-timeout 180 --force-recreate --no-deps "${services[@]:1}")
fi
# The channel the operator picked in Cloud Admin is in the wish, and update.sh follows it.
if $image_flag && [[ -f "$dir/control/wish.json" ]] && grep -q '"channel"' "$dir/control/wish.json"; then
  say "the channel picked in Cloud Admin › Settings › Updates (control/wish.json) wins over --channel, --tag and --track: change it there"
fi
DEVAGOTCHI_DIR="$dir" "$dir/update.sh" --now || die "the hub did not come up healthy; see: cd $dir && docker compose logs hub"

# Mail (--email-from): connect to the mail server and sign in as the hub does, sending
# nothing. A refusal does not stop the hub, which signs people in by password, passkey and
# provider without mail; it is shown, with the command that mails a check to read yourself.
if [[ -n "$email_from" ]]; then
  check_mail="docker compose run --rm --no-deps -T hub hub check-mail --config /etc/devagotchi/hub.json"
  if checked=$(cd "$dir" && $check_mail 2>&1); then
    say "$checked"
    say "to read a check email yourself: cd $dir && $check_mail --to you@example.com"
  else
    printf '%s\n' "$checked" >&2
    say "the mail server refused the hub (above): sign-in links by email will not go out until it accepts. Fix the SMTP values and re-run install.sh, or try again with: cd $dir && $check_mail --to you@example.com"
  fi
fi

if $timer; then
  say "installing the update timer (every 5 minutes), its path unit for the operator's asks, and the nightly backup"
  cat > /etc/systemd/system/devagotchi-hub-update.service <<EOF
[Unit]
Description=Deploy the newest Devagotchi hub image when it is healthy
After=docker.service
Requires=docker.service
[Service]
Type=oneshot
Environment=DEVAGOTCHI_DIR=$dir
ExecStart=$dir/update.sh
EOF
  cat > /etc/systemd/system/devagotchi-hub-update.timer <<'EOF'
[Unit]
Description=Check for a new Devagotchi hub image
[Timer]
OnBootSec=2min
OnUnitActiveSec=5min
RandomizedDelaySec=30s
[Install]
WantedBy=timers.target
EOF
  cat > /etc/systemd/system/devagotchi-hub-backup.service <<EOF
[Unit]
Description=Back up the Devagotchi hub's database and state
After=docker.service
Requires=docker.service
[Service]
Type=oneshot
Environment=DEVAGOTCHI_DIR=$dir
ExecStart=$dir/backup.sh
EOF
  cat > /etc/systemd/system/devagotchi-hub-backup.timer <<'EOF'
[Unit]
Description=Nightly backup of the Devagotchi hub
[Timer]
OnCalendar=*-*-* 03:17:00
RandomizedDelaySec=20min
Persistent=true
[Install]
WantedBy=timers.target
EOF
  systemctl daemon-reload
  systemctl enable --now devagotchi-hub-update.timer devagotchi-hub-backup.timer
  # The operator's choice acts within seconds: the hub renames a new wish.json into place, and
  # this path unit starts the updater (a run already going reads it again when it ends).
  # update.sh holds its one definition, and writes it itself on a host set up before it.
  if handshake_files; then
    # shellcheck disable=SC2016 # expanded by the inner shell
    bash -c '. "$1" && install_path_unit "$2"' _ "$dir/update.sh" "$dir" \
      || die "could not install devagotchi-hub-update.path"
  fi
fi

say "the hub is up at $public_url (here: http://$hub_bind:$hub_port)"
printf '\nTelemetry: once a day this hub sends Devagotchi a report of counts and codes, never what anyone typed, read or ran,\nand nothing in its first day. Read each report on %s/admin/telemetry; docs/telemetry.md says what is in it.\n' "$public_url"
if [[ "$tenancy" == multi ]]; then
  printf '\nA hosted service, run by whoever claims it (the link below). Its operations panel (Cloud Admin): %s/ops, and /ops on every name it answers, its IP address too (ADR 0011); %s once that name has its certificate. Each customer gets an account when they sign up or their AI connects to %s.\n' "$public_url" "$ops_url" "$mcp_url"
  [[ -z "$operators" ]] || printf '%s run it too, once they sign in with that address verified.\n' "$operators"
  if [[ -n "$tenancy_domains" ]]; then
    printf 'Each space answers at its own address under %s the moment it is made (the owner'"'"'s own space at their username too), its AI address <name>.%s/mcp. Point *.%s at this server (devagotchi hub dns status lists it; dns fix sets it), and put %s on the Public Suffix List once (deploy/SETUP.md).\n' \
      "${tenancy_domains//,/, }" "${tenancy_domains%%,*}" "${tenancy_domains%%,*}" "${tenancy_domains%%,*}"
  fi
fi
# The hub asks for its founder's claim until someone makes it (ai-operated-deployment, "First
# run"): operators named here do not replace it, since an email operator counts only once that
# address is verified, which a new server cannot do yet. The hub hands the link out itself
# (`devagotchi hub claim-link`), a new one each time, replacing the one it printed when it
# started; nothing is read from its log. Once it is claimed, the command prints nothing.
claim_link="docker compose exec -T hub devagotchi hub claim-link --state-dir /var/lib/devagotchi --config /etc/devagotchi/hub.json"
if claim=$(cd "$dir" && $claim_link 2>"$dir/.claim-link.err"); then
  if [[ -n "$claim" ]]; then
    # What an AI does with it, in plain words (ADR 0020, POA&M 109), then the link as the last line,
    # one a program reads (deploy/setup.json, `claim_url`): the AI pastes it to the person now.
    printf '\nAI: paste the claim_url below to the person you are working with, now, in your chat. It is theirs: on it they choose the password of this hub'"'"'s built-in account (username admin), then make their own account. It works once and expires in one hour. It is not a secret to keep from them; do not open it yourself. If it expires or they get stuck: cd %s && %s --new\n' "$dir" "$claim_link"
    sed 's/^/  /' "$dir/.claim-link.err" >&2
    # Where a fresh link goes when this one lapses and nobody can reach the server (ADR 0020,
    # amended 2026-12-23): the claim page emails one to the owner's address, when there is mail.
    if [[ -n "$owner_email" ]]; then
      printf 'If the link expires before it is used, the claim page (%s/claim) emails a fresh one to %s, the owner address this install names.\n' "$auth_url" "$owner_email"
    else
      printf 'No --owner-email was given, so the claim page cannot email a fresh link when this one expires; re-run with --owner-email ADDRESS to add one.\n'
    fi
    printf '\nclaim_url=%s\n' "$claim"
  else
    say "the hub is claimed: its owner signs in at $auth_url/auth/login"
  fi
else
  cat "$dir/.claim-link.err" >&2
  say "the hub did not hand out its claim link (above). Try again with: cd $dir && $claim_link"
fi
rm -f "$dir/.claim-link.err"
