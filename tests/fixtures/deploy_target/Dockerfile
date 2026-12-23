# A server to deploy to, for tests/deploy_view.py: Debian with an SSH daemon, a user `deploy`
# with passwordless sudo and the key the test gives it, and Docker Engine running inside
# (the container runs --privileged), so the install's stack starts in it and nowhere else.
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends openssh-server sudo ca-certificates curl gnupg jq iproute2 procps \
 && install -m 0755 -d /etc/apt/keyrings \
 && curl -fsSL https://download.docker.com/linux/debian/gpg -o /etc/apt/keyrings/docker.asc \
 && echo "deb [signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/debian bookworm stable" > /etc/apt/sources.list.d/docker.list \
 && apt-get update \
 && apt-get install -y --no-install-recommends docker-ce docker-ce-cli containerd.io docker-compose-plugin \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -m -s /bin/bash deploy \
 && echo 'deploy ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/deploy \
 && chmod 0440 /etc/sudoers.d/deploy \
 && mkdir -p /run/sshd /home/deploy/.ssh \
 && chmod 700 /home/deploy/.ssh \
 && chown deploy:deploy /home/deploy/.ssh \
 && printf 'PasswordAuthentication no\nPermitRootLogin no\n' > /etc/ssh/sshd_config.d/deploy.conf
COPY start.sh /start.sh
RUN chmod 0755 /start.sh
EXPOSE 22
CMD ["/start.sh"]
