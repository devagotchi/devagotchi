#!/usr/bin/env bash
# What the AI checks on a server before it installs (deploy/SETUP.md step preflight;
# deploy/setup.json, step preflight): run by the SSH user, from the uploaded deploy/compose
# folder, it changes nothing and prints one key=value line per fact, a missing= line for each
# thing the install cannot go without and a warn= line for each it can, in words the AI tells the
# operator as they are, then preflight=ready or preflight=missing.
#
#   bash preflight.sh [--edition commercial|self-hosted]
#
# A VM made from deploy/cloud-init.yaml has nothing missing and nothing to warn about.
set -uo pipefail

edition=self-hosted
while [[ $# -gt 0 ]]; do
  case "$1" in
    --edition) edition="${2:-}"; shift 2 ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "preflight.sh: unknown option $1" >&2; exit 2 ;;
  esac
done
[[ "$edition" == commercial || "$edition" == self-hosted ]] || { echo "preflight.sh: --edition is commercial or self-hosted" >&2; exit 2; }

missing=0
fact() { printf '%s=%s\n' "$1" "$2"; }
lack() { printf 'missing=%s\n' "$1"; missing=1; }
warn() { printf 'warn=%s\n' "$1"; }

fact edition "$edition"

# Root, or sudo that asks for no password: every command the install runs needs root, and the
# AI (or the UI's engine) adds `sudo -n`, which cannot answer a password prompt.
if [[ $EUID -eq 0 ]]; then
  as_root() { "$@"; }
  fact root yes
elif command -v sudo >/dev/null && sudo -n true 2>/dev/null; then
  as_root() { sudo -n "$@"; }
  fact root sudo
else
  as_root() { return 1; }
  fact root no
  lack "this user is not root and sudo asks it for a password: give it sudo that asks none (the setup's step sudo_password gives the one line), or sign in as root and the setup makes you an admin"
fi

# The processor and the system.
arch=$(uname -m)
fact arch "$arch"
case "$arch" in
  x86_64) ;;
  aarch64|arm64)
    [[ "$edition" == commercial ]] && lack "this server is $arch: the commercial image is built for x86_64 only today"
    ;;
  *) lack "this server is $arch: the hub's images are built for x86_64 (and the self-hosted one for arm64)" ;;
esac
os_id=unknown os_version=unknown os_words=""
if [[ -r /etc/os-release ]]; then
  # shellcheck source=/dev/null
  os_id=$(. /etc/os-release && printf '%s' "${ID:-unknown}")
  # shellcheck source=/dev/null
  os_version=$(. /etc/os-release && printf '%s' "${VERSION_ID:-unknown}")
  # shellcheck source=/dev/null
  os_words=$(. /etc/os-release && printf '%s' "${VERSION:-}")
fi
fact os "$os_id $os_version"
# The systems Docker Engine's own packages are published for, which the install takes Docker
# from: Docker's install pages list them (docs.docker.com/engine/install/ubuntu and /debian, read
# 2026-12-24: Ubuntu 26.10, 26.04 LTS, 24.04 LTS, 22.04 LTS; Debian 13 and 12). Ubuntu's interim
# releases (26.10) get nine months of updates, its LTS five years (ubuntu.com/about/release-cycle).
supported_ubuntu="26.04 24.04 22.04 26.10"
supported_debian="13 12"
supported_words="Ubuntu 26.04 LTS (recommended), 24.04 LTS, 22.04 LTS or 26.10, or Debian 13 or 12"
listed() { [[ " $1 " == *" $2 "* ]]; }
case "$os_id" in
  ubuntu)
    if ! listed "$supported_ubuntu" "$os_version"; then
      fact os_support no
      lack "this is Ubuntu $os_version, which Docker Engine's own packages are not published for: make the server with $supported_words"
    elif [[ "$os_words" == *LTS* ]]; then
      fact os_support lts
    else
      fact os_support interim
      warn "this is Ubuntu $os_version, an interim release: its updates end nine months after it came out, where Ubuntu 26.04 LTS has five years. It works; for a server you keep, make it with Ubuntu 26.04 LTS"
    fi
    ;;
  debian)
    if listed "$supported_debian" "$os_version"; then
      fact os_support stable
    else
      fact os_support no
      lack "this is Debian ${os_version}, which Docker Engine's own packages are not published for: make the server with $supported_words"
    fi
    ;;
  *)
    fact os_support no
    lack "this is ${os_id}, which the setup does not support: make the server with $supported_words"
    ;;
esac
docker_ok=false
if docker compose version >/dev/null 2>&1 || as_root docker compose version >/dev/null 2>&1; then
  docker_ok=true
fi

# Docker: the installer installs it where it is missing, but the commercial edition's registry
# login comes first, and needs it.
if $docker_ok; then
  compose=$( (docker compose version --short 2>/dev/null || as_root docker compose version --short 2>/dev/null) | head -1)
  fact docker present
  fact compose "${compose:-unknown}"
  major=${compose%%.*}; rest=${compose#*.}; minor=${rest%%.*}
  if [[ "$major" =~ ^[0-9]+$ && "$minor" =~ ^[0-9]+$ ]] && (( major < 2 || (major == 2 && minor < 23) )); then
    lack "Docker Compose is $compose: the stack needs 2.23 or later"
  fi
else
  fact docker absent
  if [[ "$edition" == commercial ]]; then
    lack "Docker is not installed, and the image registry login comes before the install: make the VM from deploy/cloud-init.yaml, or install Docker Engine with its Compose plugin"
  fi
fi

# Ports 80 and 443 free for the stack's Caddy.
if command -v ss >/dev/null; then
  for port in 80 443; do
    taken=$( (as_root ss -Hltnp "sport = :$port" 2>/dev/null || ss -Hltn "sport = :$port" 2>/dev/null) | head -1)
    if [[ -n "$taken" ]]; then
      if [[ "$taken" == *docker-proxy* || "$taken" == *caddy* ]]; then
        fact "port_$port" "a hub's Caddy already (a re-run of the install keeps it)"
      else
        fact "port_$port" taken
        lack "port $port is taken by another program ($(printf '%s' "$taken" | tr -s ' ' | cut -c1-120)): stop it, or the stack's Caddy cannot start"
      fi
    else
      fact "port_$port" free
    fi
  done
else
  warn "ss is not here, so whether ports 80 and 443 are free was not checked"
fi

# The firewall: an active one must let 22, 80 and 443 in.
if command -v ufw >/dev/null && status=$(as_root ufw status 2>/dev/null); then
  if [[ "$status" == *"Status: active"* ]]; then
    fact firewall ufw
    for port in 22 80 443; do
      if grep -Eq "^${port}(/(tcp|udp))?[[:space:]]+ALLOW" <<<"$status"; then
        fact "firewall_$port" open
      else
        lack "the firewall (ufw) is on and does not let port $port in: sudo ufw allow $port"
      fi
    done
  else
    fact firewall off
    warn "no firewall is on: the cloud-init file's ufw lines open 22, 80 and 443 and close the rest"
  fi
else
  fact firewall unknown
  warn "no ufw here, so the firewall was not checked: make sure 22, 80 and 443 reach this server and nothing else does"
fi

# SSH by key only, and security updates applied by themselves (POA&M 20).
password_auth=$(as_root sshd -T 2>/dev/null | awk '$1 == "passwordauthentication" { print $2 }')
fact ssh_password_auth "${password_auth:-unknown}"
[[ "$password_auth" == yes ]] && warn "SSH accepts passwords: set PasswordAuthentication no (the cloud-init file's ssh_pwauth: false) once your key signs in"
if [[ -r /etc/apt/apt.conf.d/20auto-upgrades ]] && grep -Eq 'Unattended-Upgrade[^0-9]*"1"' /etc/apt/apt.conf.d/20auto-upgrades; then
  fact unattended_upgrades on
else
  fact unattended_upgrades off
  warn "security updates are not applied by themselves: install unattended-upgrades (the cloud-init file does)"
fi

# Room, as it is: the AI tells the operator, who sized the VM.
fact memory_mb "$(awk '/^MemTotal:/ { printf "%d", $2 / 1024 }' /proc/meminfo 2>/dev/null)"
fact disk_free_gb "$(df -Pk / 2>/dev/null | awk 'NR == 2 { printf "%d", $4 / 1048576 }')"

# The network the install needs: Docker's packages and the image registry.
reach() { curl -sS -o /dev/null -m 10 -w '%{http_code}' "$1" 2>/dev/null || true; }
command -v curl >/dev/null || warn "curl is not here, so whether this server reaches the image registry and Docker's packages was not checked (the installer installs curl)"
command -v curl >/dev/null && for pair in registry=https://ghcr.io/v2/ docker_packages=https://download.docker.com/; do
  name=${pair%%=*} site=${pair#*=}
  code=$(reach "$site")
  if [[ "$code" =~ ^[1-5][0-9][0-9]$ ]]; then
    fact "reaches_$name" "$code"
  else
    fact "reaches_$name" no
    lack "this server cannot reach $site: the install pulls from it"
  fi
done

if (( missing )); then fact preflight missing; exit 1; fi
fact preflight ready
