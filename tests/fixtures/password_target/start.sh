#!/bin/sh
# keeper's password, from the test (PASSWORD), then the SSH daemon in front. No key is installed.
set -eu
printf 'keeper:%s\n' "$PASSWORD" | chpasswd
ssh-keygen -A >/dev/null
exec /usr/sbin/sshd -D -e
