# A fresh server as a cloud or a hypervisor hands it over, for tests/deploy_sign_in.py: Ubuntu with
# an SSH daemon and sudo, nothing of the product. The test signs in to it with one key as each of
# these, and the setup run finds which it is:
#   root    root itself (the run makes the admin, proves its login, then closes root's login)
#   helper  a user with sudo that asks for no password (the run goes straight on)
#   asker   a user in the sudo group whose sudo asks for a password (the run stops with the line)
#   plain   a user with no sudo at all (the run stops with the steps)
# UBUNTU names the release (default 26.04, the LTS the runbook recommends); SUDO the package that
# gives sudo (sudo-rs, Ubuntu's default since 25.10, or sudo, the original).
ARG UBUNTU=26.04
FROM ubuntu:${UBUNTU}
ARG SUDO=sudo-rs
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends openssh-server "$SUDO" \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -m -s /bin/bash -G sudo helper \
 && echo 'helper ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/helper \
 && chmod 0440 /etc/sudoers.d/helper \
 && useradd -m -s /bin/bash -G sudo asker \
 && echo 'asker:not-typed-by-anyone-1' | chpasswd \
 && useradd -m -s /bin/bash plain \
 && mkdir -p /run/sshd
COPY start.sh /start.sh
RUN chmod 0755 /start.sh
EXPOSE 22
CMD ["/start.sh"]
