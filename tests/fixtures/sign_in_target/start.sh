#!/bin/sh
# The key the test gives (AUTHORIZED_KEY) for root and each user, then the SSH daemon in front.
set -eu
for home in /root /home/helper /home/asker /home/plain; do
  install -d -m 0700 "$home/.ssh"
  printf '%s\n' "$AUTHORIZED_KEY" > "$home/.ssh/authorized_keys"
  chmod 0600 "$home/.ssh/authorized_keys"
  [ "$home" = /root ] || chown -R "$(basename "$home"):$(basename "$home")" "$home/.ssh"
done
ssh-keygen -A >/dev/null
exec /usr/sbin/sshd -D -e
