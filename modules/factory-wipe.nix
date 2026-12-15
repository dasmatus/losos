# The boot-time wipe of an erase (backend/src/erase.rs).
#
# lososd leaves a marker on /persist and reboots; early in the next boot,
# before sysinit.target and before any service that owns the data has
# started, this deletes everything the owner's use of the box left on
# /persist, and the marker last, so an interrupted wipe runs again.
#
# A KEEP-LIST, NOT A DELETE-LIST. impermanence persists all of /var, and a
# list of what to delete misses whatever a module adds later (Office, Mail,
# the NT hashes, Podman apps and onion keys all outlived an erase that way).
# So every entry under /persist/var goes except `keep`. /etc/nixos's git
# history is the owner's settings commit by commit, so it starts again with
# one commit of the tree as it stands, as the installer leaves it.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  enabled = config.losos.backend.package != null;
  marker = "/persist/.losos-factory-wipe";
  fill = "/persist/.losos-factory-wipe-fill";

  # Relative to /persist/var. Only these, and the directories that lead to
  # them, survive.
  keep = [
    # The accounts' uids and gids (services.userborn), so the files in
    # /nix and /persist keep their owners.
    "lib/nixos"
    "lib/userborn"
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
    # Made immutable by NixOS, and empty by definition.
    "empty"
    # Links into /run that activation made before this unit starts.
    "run"
    "lock"
  ];
  # Every directory a kept path is inside of: walked into, never deleted.
  parentsOf =
    path:
    let
      parts = lib.splitString "/" path;
    in
    lib.genList (n: lib.concatStringsSep "/" (lib.take (n + 1) parts)) (builtins.length parts - 1);
  walk = lib.unique (lib.concatMap parentsOf keep);

  # Emptied, not removed. impermanence bind-mounts each of these on its own,
  # and a source deleted under a live bind mount leaves the mount on a
  # directory nothing can create files in: the credential store came back
  # like that, the admin token could not be sealed, and lososd stopped on
  # every start. The three data domains' modes are the isolation model too.
  emptyDirs = [
    "/persist/home/notshared/data"
    "/persist/home/shared/data"
    "/persist/home/kindashared/data"
    # Every credential the box sealed (modules/credentials.nix).
    "/persist/etc/credstore.encrypted"
    "/persist/etc/rancher"
  ];

  wipeScript = pkgs.writeShellApplication {
    name = "losos-factory-wipe";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.findutils
      pkgs.git
      pkgs.util-linux
    ];
    text = ''
      echo "erase: deleting the owner's data"
      failed=0
      declare -A keep walk
      for p in ${lib.escapeShellArgs keep}; do keep[$p]=1; done
      for p in ${lib.escapeShellArgs walk}; do walk[$p]=1; done

      remove() {
        if ! rm -rf --one-file-system "$1"; then
          echo "erase: could not delete $1" >&2
          failed=1
        fi
      }

      # Everything under /persist/var/$1 that is not kept.
      sweep() {
        local base="/persist/var''${1:+/$1}" entry rel
        for entry in "$base"/* "$base"/.[!.]* "$base"/..?*; do
          [ -e "$entry" ] || [ -L "$entry" ] || continue
          rel=''${entry#/persist/var/}
          if [ -n "''${keep[$rel]:-}" ]; then
            continue
          elif [ -n "''${walk[$rel]:-}" ] && [ -d "$entry" ] && [ ! -L "$entry" ]; then
            sweep "$rel"
          else
            remove "$entry"
          fi
        done
      }
      [ -d /persist/var ] && sweep ""

      # fscrypt's protector metadata: the old keys were under /var/secrets,
      # so losos-fscrypt-setup makes new ones.
      remove /persist/.fscrypt
      for d in ${lib.escapeShellArgs emptyDirs}; do
        if [ -d "$d" ]; then
          find "$d" -mindepth 1 -maxdepth 1 -exec rm -rf --one-file-system {} + || failed=1
        fi
      done

      if [ -d /persist/etc/nixos/.git ]; then
        echo "erase: starting the settings' history again"
        export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
        remove /persist/etc/nixos/.git
        if ! (
          cd /persist/etc/nixos
          git init -q
          git add -A
          git -c user.email=losos@local -c user.name=losos-install commit -qm "losos install"
        ); then
          echo "erase: could not start /etc/nixos's history again" >&2
          failed=1
        fi
      fi

      # rm frees blocks but leaves what was in them, and the TPM opens the
      # volume with no PCRs, so another boot medium could read the old
      # owner's files back out of free space. Filling every free block once
      # overwrites them; the fill goes before the marker, so it is redone
      # if the boot is cut short.
      echo "erase: overwriting the free space"
      # ext4 hands out a freed block only once the journal has committed
      # its release, so the deletions above are synced first.
      sync -f /persist
      # ext4 also keeps a few thousand clusters back from every writer, root
      # included; let the fill have them too for the moment it runs.
      held=""
      knob=""
      if src=$(findmnt -no SOURCE /persist) && dev=$(realpath "$src"); then
        knob=/sys/fs/ext4/$(basename "$dev")/reserved_clusters
        if [ -w "$knob" ] && held=$(cat "$knob"); then
          echo 0 > "$knob" || held=""
        fi
      fi
      # Direct writes: through the page cache, the pages still unwritten
      # when the disk runs full are dropped by the rm, and so are the blocks
      # they were meant to cover.
      dd if=/dev/zero of=${fill} bs=4M oflag=direct status=none 2>/dev/null || true
      sync ${fill}
      rm -f ${fill}
      if [ -n "$held" ]; then
        echo "$held" > "$knob" || true
      fi

      sync
      if [ "$failed" != 0 ]; then
        echo "erase: some data could not be deleted; the next boot tries again" >&2
        exit 1
      fi
      # Last, so an interrupted wipe runs again on the next boot.
      rm -f ${marker}
      sync
      echo "erase: done; the box starts as on its first boot"
    '';
  };
in
{
  config = lib.mkIf enabled {
    systemd.services.lososd.environment.LOSOS_WIPE_MARKER = marker;

    systemd.services.losos-factory-wipe = {
      description = "Delete the owner's data after an erase";
      wantedBy = [ "sysinit.target" ];
      before = [
        "sysinit.target"
        "systemd-tmpfiles-setup.service"
        "systemd-journal-flush.service"
      ];
      after = [ "local-fs.target" ];
      unitConfig = {
        DefaultDependencies = false;
        ConditionPathExists = marker;
        RequiresMountsFor = [ "/persist" ];
      };
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe wipeScript;
      };
    };
  };
}
