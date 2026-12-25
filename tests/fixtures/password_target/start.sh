#!/bin/sh
# keeper's password, from the test (PASSWORD), and root's when it gives one (ROOT_PASSWORD: a
# server handed over with root and its password), then the SSH daemon in front. No key is installed.
set -eu
printf 'keeper:%s\n' "$PASSWORD" | chpasswd
if [ -n "${ROOT_PASSWORD:-}" ]; then
  printf 'root:%s\n' "$ROOT_PASSWORD" | chpasswd
  printf 'PermitRootLogin yes\n' >> /etc/ssh/sshd_config.d/50-cloud-init.conf
fi
ssh-keygen -A >/dev/null
exec /usr/sbin/sshd -D -e
