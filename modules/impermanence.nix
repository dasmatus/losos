# Impermanence, through losos-project/common's module
# (losos.common.impermanence): /persist (encrypted, see disko.nix) holds all
# durable state; the root is tmpfs and is rebuilt every boot. Directories
# listed here are bind-mounted from /persist back onto the volatile root.
#
# The common module also marks /persist neededForBoot and creates every
# source below by numeric uid and gid before impermanence's own activation
# step. That step chowns by name, and inside `nixos-install`'s chroot
# activation this appliance has no passwd file yet (users come from
# services.userborn at boot), so it used to fail on every install with
# `chown: invalid user: 'root:root'`. Every user and group persisted for
# here has a fixed id (modules/configuration.nix); a missing one stops the
# evaluation. The demo disk image (nix/disk-images.nix) forces
# environment.persistence to { }, and the common module then adds nothing.
{
  losos.common.impermanence = {
    enable = true;
    path = "/persist";
    hideMounts = true;
    # The sources are created by numeric id before impermanence's own
    # step: under userborn there is no passwd file during the install's
    # chroot activation, and impermanence chowns by name.
    createSourcesByNumber = true;

    directories = [
      "/nix" # the nix store, so packages survive reboot
      "/var" # service state: losos-cloud, losos-repos, k3s, Docker Swarm, /var/secrets, etc.
      "/etc/ssh" # host keys
      "/etc/keys" # LUKS keyfile source, so auto-upgrade rebuilds can re-bake the initrd
      "/etc/nixos" # the flake source, so auto-upgrade can rebuild without a remote
      # Node identity under /etc/rancher. /var already covers the local k3s
      # state (/var/lib/rancher/k3s), but NOT this: a node password under
      # /etc/rancher/node placed on a tmpfs root is regenerated every boot and
      # the server refuses a rejoin. Keeping this path preserves the node
      # identity across reboots with no shell needed to repair it.
      "/etc/rancher"
      # Every secret of the box, each sealed with systemd-creds to the TPM or
      # the host key (modules/credentials.nix). systemd looks for credentials
      # here by name, and /etc is tmpfs: without this line every service that
      # reads one fails on the next boot, and every secret is made anew.
      {
        directory = "/etc/credstore.encrypted";
        mode = "0700";
      }
      "/home/notshared/data"
      "/home/shared/data"
      "/home/kindashared/data"
      # Service state lives under /var/lib/{losos-cloud,losos-repos} and is covered
      # by the whole-/var bind mount above; so are lososd's
      # /var/lib/losos/state.json, the container images and local k3s state
      # under /var/lib/rancher, and the secrets at /var/secrets (the admin
      # token lososd mints, the proxy and mesh tokens).
    ];

    files = [
      "/etc/machine-id"
    ];
  };
}
