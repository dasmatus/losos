# The boot-time wipe of an erase (backend/src/erase.rs), by
# losos-project/common's factory-wipe module (losos.common.factoryWipe)
# with LosOS's lists.
#
# lososd leaves a marker on /persist and reboots; early in the next boot,
# before sysinit.target and before any service that owns the data has
# started, this deletes everything the owner's use of the box left on
# /persist, and the marker last, so an interrupted wipe runs again.
#
# A KEEP-LIST, NOT A DELETE-LIST. impermanence persists all of /var, and a
# list of what to delete misses whatever a module adds later (Office, Mail,
# the NT hashes, Podman apps and onion keys all outlived an erase that way).
# So every entry under /persist/var goes except `keep` (and what common
# keeps on every system: the accounts' ids, `empty`, `run` and `lock`).
# /etc/nixos's git history is the owner's settings commit by commit, so it
# starts again with one commit of the tree as it stands, as the installer
# leaves it.
{ config, lib, ... }:

let
  cfg = config.losos.common.factoryWipe;
in
{
  imports = [ "${import ../nix/common.nix}/modules/factory-wipe" ];

  config = lib.mkIf (config.losos.backend.package != null) {
    losos.common.factoryWipe = {
      enable = true;
      # Relative to /persist/var. Only these, and the directories that lead
      # to them, survive.
      keep = [
        # What the erase gave up outside the box (backend/src/erase.rs).
        "lib/losos-erase"
        # Which LUKS slot holds the recovery code (modules/network-unlock.nix).
        # Without it the new code is added beside the old one, and the old
        # owner's code would still open the disk.
        "lib/losos-unlock"
        # Published model weights (modules/builder.nix), gigabytes to fetch
        # again. Ollama's own key beside them goes.
        "lib/ollama/models"
        "lib/private/ollama/models"
      ];
      # Emptied, not removed. impermanence bind-mounts each of these on its
      # own, and a source deleted under a live bind mount leaves the mount on
      # a directory nothing can create files in: the credential store came
      # back like that, the admin token could not be sealed, and lososd
      # stopped on every start. The three data domains' modes are the
      # isolation model too.
      empty = [
        "/persist/home/notshared/data"
        "/persist/home/shared/data"
        "/persist/home/kindashared/data"
        # Every credential the box sealed (modules/credentials.nix).
        "/persist/etc/credstore.encrypted"
        "/persist/etc/rancher"
      ];
      # fscrypt's protector metadata: the old keys were under /var/secrets,
      # so losos-fscrypt-setup makes new ones.
      remove = [ "/persist/.fscrypt" ];
      history = {
        repositories = [ "/persist/etc/nixos" ];
        name = "losos-install";
        email = "losos@local";
        message = "losos install";
      };
    };

    systemd.services.lososd.environment.LOSOS_WIPE_MARKER = cfg.marker;
  };
}
