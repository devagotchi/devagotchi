#!/usr/bin/env bash
# The server's admin, for the setup run (deploy/SETUP.md, "Who I sign in as"; deploy/setup.json,
# steps server_login, admin_make and root_close). Run from the uploaded deploy/compose folder, it
# prints one key=value line per fact, in words the AI tells the operator as they are; when it
# stops, its last line says why and what to do.
#
#   bash admin.sh who
#       Changes nothing: who this SSH login is (login=root, sudo for sudo that asks no password,
#       sudo_password for sudo that asks one, no_sudo) and which system the server runs (os=).
#   bash admin.sh make --user NAME --key same|KEY
#       As root: the admin NAME, with sudo that asks no password (a file in /etc/sudoers.d,
#       checked by visudo first) and the SSH key that signs in as root now (same), or KEY, one
#       public key line. Root's own login is not touched. Run again, it keeps what it made.
#   bash admin.sh close-root --user NAME
#       As root through sudo, from NAME's own login (proven a step before): root no longer signs
#       in over SSH, and nobody signs in with a password (an sshd_config.d file, checked by
#       sshd -t), then the SSH daemon reloads. Sessions already open stay open.
set -euo pipefail

fact() { printf '%s=%s\n' "$1" "$2"; }
# The last line says why it stopped, for the operator.
stop() { printf 'stopped: %s\n' "$*"; exit 1; }

# The usual Linux rules for a new user's name (useradd's): lowercase, a letter first, then
# letters, digits, - and _, at most 32. The one home of the rule; setup.json's admin_user says it too.
name_rule='^[a-z][a-z0-9_-]{0,31}$'
# What a public key line looks like: its type, its base64 body, a comment if any.
key_rule='^(ssh-ed25519|ssh-rsa|ecdsa-sha2-nistp(256|384|521)|sk-ssh-ed25519@openssh\.com|sk-ecdsa-sha2-nistp256@openssh\.com) [A-Za-z0-9+/]+={0,3}( [^[:cntrl:]]*)?$'
sudoers_of() { printf '/etc/sudoers.d/90-devagotchi-%s' "$1"; }
# Written before 50-cloud-init.conf: sshd keeps the first value it reads.
sshd_drop_in=/etc/ssh/sshd_config.d/10-devagotchi.conf

who() {
  local user login
  user=$(id -un)
  fact user "$user"
  if [[ $EUID -eq 0 ]]; then
    login=root
  elif command -v sudo >/dev/null && sudo -n true 2>/dev/null; then
    login=sudo
  elif command -v sudo >/dev/null && id -nG | tr ' ' '\n' | grep -qxE 'sudo|admin|wheel'; then
    # In the group that sudo lets in, and sudo asks for a password that nothing here can type.
    login=sudo_password
  else
    login=no_sudo
  fi
  local id=unknown version=unknown pretty=unknown
  if [[ -r /etc/os-release ]]; then
    # shellcheck source=/dev/null
    id=$(. /etc/os-release && printf '%s' "${ID:-unknown}")
    # shellcheck source=/dev/null
    version=$(. /etc/os-release && printf '%s' "${VERSION_ID:-unknown}")
    # shellcheck source=/dev/null
    pretty=$(. /etc/os-release && printf '%s' "${PRETTY_NAME:-unknown}")
  fi
  fact os "$id $version ($pretty)"
  case "$login" in
    root) fact says "I sign in as root: next I ask you for your admin's username, make it, prove it signs in, then close root's SSH login" ;;
    sudo) fact says "I sign in as $user, whose sudo asks no password: nothing to change, on to the checks" ;;
    sudo_password) fact says "I sign in as $user, whose sudo asks for a password, which I never type: the next step gives you the one line that fixes it" ;;
    no_sudo) fact says "I sign in as $user, who cannot become root, and the install needs root: the next step says how to fix it" ;;
  esac
  fact login "$login"
}

# The keys that sign in as root today, one per line: a key root's file runs a fixed command for
# (a cloud image's "sign in as ubuntu instead") is no person's login, and is left out.
roots_keys() {
  local file=/root/.ssh/authorized_keys
  [[ -s "$file" ]] || stop "root has no SSH key in $file, so there is no key to give the admin: give one (admin_ssh, a public key line)"
  grep -Ev '^[[:space:]]*(#|$)' "$file" | grep -v 'command=' || true
}

make_admin() {
  local user="" key=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --user) user="${2:-}"; shift 2 ;;
      --key) key="${2:-}"; shift 2 ;;
      *) stop "unknown option $1" ;;
    esac
  done
  [[ $EUID -eq 0 ]] || stop "making the admin needs root: this step runs only when I sign in as root"
  [[ "$user" =~ $name_rule ]] || stop "$user is not a username a server takes: lowercase letters, digits, - and _, a letter first, at most 32"
  [[ "$user" != root ]] || stop "root is the login this takes you off: choose another name"
  local keys
  if [[ "$key" == same ]]; then
    keys=$(roots_keys)
    [[ -n "$keys" ]] || stop "every key root has runs a fixed command, so none signs in as a person: give the admin a public key line instead"
  else
    [[ "$key" =~ $key_rule ]] || stop "that is not one SSH public key line (it starts ssh-ed25519, ssh-rsa or ecdsa-sha2-; never give a private key)"
    keys="$key"
  fi
  printf '%s\n' "$keys" | ssh-keygen -l -f - >/dev/null 2>&1 || stop "ssh-keygen does not read the admin's key as a public key"

  # sudo itself: a minimal Debian made with a root password has none.
  if ! command -v sudo >/dev/null || ! command -v visudo >/dev/null; then
    command -v apt-get >/dev/null || stop "this server has no sudo and no apt-get to install it"
    DEBIAN_FRONTEND=noninteractive apt-get update -q >/dev/null
    DEBIAN_FRONTEND=noninteractive apt-get install -yq sudo >/dev/null || stop "sudo could not be installed (apt-get install sudo)"
    fact sudo installed
  fi

  local grant
  grant=$(sudoers_of "$user")
  if id -u "$user" >/dev/null 2>&1; then
    [[ -f "$grant" ]] || stop "a user named $user is already on this server, and this setup did not make it: choose another name"
    fact admin_made "before, by this setup: kept"
  else
    local groups=()
    getent group sudo >/dev/null && groups=(-G sudo)
    useradd --create-home --shell /bin/bash --user-group "${groups[@]}" "$user"
    # No password at all ('*'): it signs in by its key alone, and sudo asks it for none.
    usermod -p '*' "$user"
    fact admin_made now
  fi

  # Sudo that asks no password: checked by visudo before it is put in place, then tried.
  local draft
  draft=$(mktemp)
  printf '%s ALL=(ALL) NOPASSWD:ALL\n' "$user" > "$draft"
  chmod 0440 "$draft"
  if ! visudo -c -f "$draft" >/dev/null; then
    rm -f "$draft"
    stop "visudo refused the sudo line for $user, so it was not put in place"
  fi
  install -m 0440 -o root -g root "$draft" "$grant"
  rm -f "$draft"
  fact admin_sudo "no password ($grant, checked by visudo)"

  # The key: the admin's own ~/.ssh, its alone.
  local home group
  home=$(getent passwd "$user" | cut -d: -f6)
  group=$(id -gn "$user")
  install -d -m 0700 -o "$user" -g "$group" "$home/.ssh"
  draft=$(mktemp)
  printf '%s\n' "$keys" > "$draft"
  install -m 0600 -o "$user" -g "$group" "$draft" "$home/.ssh/authorized_keys"
  rm -f "$draft"
  fact admin_keys "$(grep -c . "$home/.ssh/authorized_keys") in $home/.ssh/authorized_keys"

  runuser -u "$user" -- sudo -n true 2>/dev/null || stop "$user was made, but its sudo still asks for a password: /etc/sudoers on this server does not read /etc/sudoers.d"
  fact admin_user "$user"
  fact admin ready
}

close_root() {
  local user=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --user) user="${2:-}"; shift 2 ;;
      *) stop "unknown option $1" ;;
    esac
  done
  [[ "$user" =~ $name_rule && "$user" != root ]] || stop "--user names the admin this setup made"
  [[ $EUID -eq 0 ]] || stop "closing root's login needs root: run it through sudo"
  # Only from the admin's own login, proven a step before: a failed admin can never lock anyone out.
  [[ "${SUDO_USER:-}" == "$user" ]] || stop "this runs only from $user's own SSH login (through sudo), so that login is proven to work first"
  local home
  home=$(getent passwd "$user" | cut -d: -f6)
  [[ -s "$home/.ssh/authorized_keys" ]] || stop "$user has no SSH key, so closing root's login could lock you out: nothing was changed"
  [[ -f "$(sudoers_of "$user")" ]] || stop "$user has no sudo from this setup, so closing root's login could lock you out: nothing was changed"
  grep -Eiq '^[[:space:]]*Include[[:space:]]+/etc/ssh/sshd_config\.d/' /etc/ssh/sshd_config \
    || stop "/etc/ssh/sshd_config reads no /etc/ssh/sshd_config.d folder, so nothing was changed: add 'Include /etc/ssh/sshd_config.d/*.conf' at its top"

  local before=""
  [[ -f "$sshd_drop_in" ]] && before=$(cat "$sshd_drop_in")
  local draft
  draft=$(mktemp)
  cat > "$draft" <<EOF
# Written by the setup (deploy/compose/admin.sh close-root): $user signs in with its SSH key and
# becomes root through sudo; root does not sign in over SSH, and nobody signs in with a password.
PermitRootLogin no
PasswordAuthentication no
KbdInteractiveAuthentication no
EOF
  install -m 0644 -o root -g root "$draft" "$sshd_drop_in"
  rm -f "$draft"
  if ! checked=$(sshd -t 2>&1); then
    if [[ -n "$before" ]]; then printf '%s\n' "$before" > "$sshd_drop_in"; else rm -f "$sshd_drop_in"; fi
    stop "sshd -t refused the change, so it was taken back: $checked"
  fi
  # What sshd will do, as it reads every file: an earlier file wins over this one.
  local settings
  settings=$(sshd -T 2>/dev/null)
  for want in "permitrootlogin no" "passwordauthentication no"; do
    grep -qx "$want" <<<"$settings" || stop "sshd still reads '${want% no} $(awk -v k="${want% no}" '$1 == k { print $2 }' <<<"$settings")' from a file read before $sshd_drop_in (in /etc/ssh/sshd_config.d or sshd_config): change it there, then press Try again"
  done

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
  fact sshd_config "$sshd_drop_in (checked by sshd -t)"
  fact password_login closed
  fact admin_user "$user"
  fact root_login closed
}

mode="${1:-}"
[[ $# -gt 0 ]] && shift
case "$mode" in
  who) who ;;
  make) make_admin "$@" ;;
  close-root) close_root "$@" ;;
  -h|--help) sed -n '2,17p' "$0" ;;
  *) printf 'admin.sh: who, make or close-root (--help)\n' >&2; exit 2 ;;
esac
