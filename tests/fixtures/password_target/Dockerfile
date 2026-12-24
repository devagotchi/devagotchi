# A server as a provider hands it over, for tests/deploy_password.py (POA&M 324): Ubuntu with an SSH
# daemon that takes passwords and sudo, nothing of the product, and no SSH key anywhere. Its one
# user, keeper, signs in with the password the test gives (PASSWORD) and becomes root through sudo
# with no password. A cloud image's 50-cloud-init.conf says PasswordAuthentication yes, as one made
# with ssh_pwauth does: the setup's own file must be read before it.
ARG UBUNTU=24.04
FROM ubuntu:${UBUNTU}
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends openssh-server sudo \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -m -s /bin/bash -G sudo keeper \
 && echo 'keeper ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/keeper \
 && chmod 0440 /etc/sudoers.d/keeper \
 && mkdir -p /run/sshd /etc/ssh/sshd_config.d \
 && printf 'PasswordAuthentication yes\n' > /etc/ssh/sshd_config.d/50-cloud-init.conf
COPY start.sh /start.sh
RUN chmod 0755 /start.sh
EXPOSE 22
CMD ["/start.sh"]
