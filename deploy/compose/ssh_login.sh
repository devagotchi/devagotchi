#!/usr/bin/env bash
# Signing in with a key in place of a password, for the setup run (deploy/setup.json, steps
# ssh_key_install and ssh_passwords_off; POA&M 324). The run signed in with the password the
# operator keeps in their vault on their own computer; this puts their own SSH key on the server,
# then, once the key alone has signed in, turns password logins off. Run from the uploaded
# deploy/compose folder, it prints one key=value line per fact; when it stops, its last line says
# why and what to do.
#
#   bash ssh_login.sh key --key 'ssh-ed25519 AAAA... comment'
#       As the SSH user: the public key line added to ~/.ssh/authorized_keys, once (the folder and
#       the file made owner-only when missing). Nothing else changes.
#   bash ssh_login.sh passwords-off
#       As root (through sudo): nobody signs in with a password from now on, only with a key (a
#       file in /etc/ssh/sshd_config.d, checked by sshd -t, taken back when refused), then the SSH
#       daemon reloads. Sessions already open stay open.
set -euo pipefail

fact() { printf '%s=%s\n' "$1" "$2"; }
# The last line says why it stopped, for the operator.
stop() { printf 'stopped: %s\n' "$*"; exit 1; }

# What a public key line looks like: its type, its base64 body, a comment if any.
key_rule='^(ssh-ed25519|ssh-rsa|ecdsa-sha2-nistp(256|384|521)|sk-ssh-ed25519@openssh\.com|sk-ecdsa-sha2-nistp256@openssh\.com) [A-Za-z0-9+/]+={0,3}( [^[:cntrl:]]*)?$'
# Read before 50-cloud-init.conf, which may say yes: sshd keeps the first value it reads.
drop_in=/etc/ssh/sshd_config.d/10-devagotchi-passwords.conf

install_key() {
  local key=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --key) key="${2:-}"; shift 2 ;;
      *) stop "unknown option $1" ;;
    esac
  done
  [[ "$key" =~ $key_rule ]] || stop "that is not one SSH public key line (it starts ssh-ed25519, ssh-rsa or ecdsa-sha2-; never give a private key)"
  printf '%s\n' "$key" | ssh-keygen -l -f - >/dev/null 2>&1 || stop "ssh-keygen does not read it as a public key"
  umask 077
  install -d -m 0700 "$HOME/.ssh"
  local file="$HOME/.ssh/authorized_keys"
  touch "$file"
  chmod 0600 "$file"
  if grep -qxF -- "$key" "$file"; then
    fact key_added "no: it was there already"
  else
    printf '%s\n' "$key" >> "$file"
    fact key_added yes
  fi
  fact ssh_key_for "$(id -un) ($file)"
  fact ssh_key installed
}

passwords_off() {
  [[ $EUID -eq 0 ]] || stop "turning password logins off needs root: run it through sudo"
  local user="${SUDO_USER:-root}" home
  home=$(getent passwd "$user" | cut -d: -f6)
  [[ -s "$home/.ssh/authorized_keys" ]] || stop "$user has no SSH key, so turning passwords off could lock you out: nothing was changed"
  grep -Eiq '^[[:space:]]*Include[[:space:]]+/etc/ssh/sshd_config\.d/' /etc/ssh/sshd_config \
    || stop "/etc/ssh/sshd_config reads no /etc/ssh/sshd_config.d folder, so nothing was changed: add 'Include /etc/ssh/sshd_config.d/*.conf' at its top"
  install -d -m 0755 /etc/ssh/sshd_config.d
  local before="" draft checked settings
  [[ -f "$drop_in" ]] && before=$(cat "$drop_in")
  draft=$(mktemp)
  cat > "$draft" <<EOF
# Written by the setup (deploy/compose/ssh_login.sh passwords-off): $user signs in with an SSH key;
# nobody signs in with a password.
PasswordAuthentication no
KbdInteractiveAuthentication no
EOF
  install -m 0644 -o root -g root "$draft" "$drop_in"
  rm -f "$draft"
  if ! checked=$(sshd -t 2>&1); then
    if [[ -n "$before" ]]; then printf '%s\n' "$before" > "$drop_in"; else rm -f "$drop_in"; fi
    stop "sshd -t refused the change, so it was taken back: $checked"
  fi
  # What sshd will do, as it reads every file: an earlier file wins over this one.
  settings=$(sshd -T 2>/dev/null)
  grep -qx "passwordauthentication no" <<<"$settings" \
    || stop "sshd still reads 'passwordauthentication $(awk '$1 == "passwordauthentication" { print $2 }' <<<"$settings")' from a file read before $drop_in: change it there, then press Try again"

  # The daemon reads it now; open sessions, this one too, stay open.
  if [[ -d /run/systemd/system ]] && command -v systemctl >/dev/null; then
    local unit reloaded=false
    for unit in ssh.service sshd.service; do
      if systemctl cat "$unit" >/dev/null 2>&1; then
        systemctl reload-or-restart "$unit" && reloaded=true
        break
      fi
    done
    $reloaded || stop "the SSH daemon could not be reloaded (systemctl reload ssh): the change is in place and takes effect when it restarts"
  elif [[ -s /run/sshd.pid ]]; then
    kill -HUP "$(cat /run/sshd.pid)" || stop "the SSH daemon could not be reloaded (kill -HUP): the change is in place and takes effect when it restarts"
  else
    stop "no systemd and no /run/sshd.pid here, so the SSH daemon was not reloaded: the change takes effect when it restarts"
  fi
  fact sshd_config "$drop_in (checked by sshd -t)"
  fact signs_in "$user, with an SSH key"
  fact password_login closed
}

mode="${1:-}"
[[ $# -gt 0 ]] && shift
case "$mode" in
  key) install_key "$@" ;;
  passwords-off) passwords_off "$@" ;;
  -h|--help) sed -n '2,16p' "$0" ;;
  *) printf 'ssh_login.sh: key or passwords-off (--help)\n' >&2; exit 2 ;;
esac
