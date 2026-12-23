# autoprovision, box side (backend/src/autoprovision.rs):
#
# with `losos.autoprovision.enable`, lososd's configuration reconciler
# (backend/src/config_repo.rs) also keeps `/etc/nixos` in step with the
# mesh's configuration folder: every mesh box runs the same
# `modules/overrides.nix`. The folder is a hivemind folder
# (backend/src/mesh_folder.rs, modules/hivemind.nix) every box holds and
# gathers from the boxes it is paired with; each box writes only its own
# copy. A netbooted machine, which has no paired box yet, installs from the
# git mirror instead (`losos.autoprovision.mirror`, `losos-ctl provision`).
#
# Nobody's word is taken unchecked: every copy carries its box's Ed25519
# signature (`backend/src/mesh_sign.rs`, the key is the `mesh-config-key`
# credential below), and a take needs one by a key in
# `losos.autoprovision.trustedKeys` or the box's own, dated neither ahead of
# the clock nor before what the box has, leaving the owner-only settings
# alone, and then the same gates an Apply goes through
# (`backend/src/losos.rs` `gate_overrides`).
#
# The installer side lives in the same module set's `modules/installer.nix`
# (the environment its `losos-autoprovision` wrapper carries) and in the
# netboot flavor of the medium (`nixosConfigurations.netboot`, flake.nix).
{
  lib,
  config,
  ...
}:

let
  cfg = config.losos.autoprovision;
  hive = config.losos.hivemind;
  daemonOn = config.losos.backend.package != null;
  on = daemonOn && cfg.enable;
  slugOk = builtins.match "[a-z0-9][a-z0-9-]{0,31}" cfg.box != null;
  # An Ed25519 public key: 32 bytes in padded base64 (44 characters).
  keyOk = k: builtins.match "ed25519:[A-Za-z0-9+/]{43}=" k != null;
  badKeys = builtins.filter (k: !keyOk k) cfg.trustedKeys;
in
{
  config = lib.mkMerge [
    {
      assertions = [
        {
          assertion = on -> (hive.enable && hive.package != null);
          message =
            "losos.autoprovision.enable keeps the mesh's configuration in step over hivemind:"
            + " it needs losos.hivemind.enable and losos.hivemind.package";
        }
        {
          assertion = badKeys == [ ];
          message =
            "losos.autoprovision.trustedKeys must be ed25519:<base64 of 32 bytes>, got: "
            + lib.concatStringsSep ", " badKeys;
        }
        {
          assertion = !cfg.enable || slugOk;
          message =
            "losos.autoprovision.box must be lowercase letters, digits and" + " dashes, at most 32 characters";
        }
      ];
    }

    (lib.mkIf on {
      # The fields `backend/src/autoprovision.rs` reads.
      systemd.services.lososd.environment = {
        # The control socket modules/hivemind.nix gives losos-hivemind.
        LOSOS_MESH_HIVEMIND = "/run/losos-hivemind/control.sock";
        LOSOS_MESH_CONFIG_BOX = cfg.box;
        LOSOS_MESH_TRUSTED_KEYS = lib.concatStringsSep " " cfg.trustedKeys;
        LOSOS_MESH_KEY_FILE = "%d/mesh-config-key";
      }
      # A box in the mesh also joins its Swarm over the same hivemind:
      # the paired boxes hand each other the join tokens, signed with the
      # same key (backend/src/docker/hive.rs).
      // lib.optionalAttrs config.losos.cluster.enable {
        LOSOS_SWARM_HIVEMIND = "/run/losos-hivemind/control.sock";
        # Its node's losos.sharing label: shared work goes only where it is 1.
        LOSOS_SWARM_SHARING = if config.losos.sharingMyStorage then "1" else "0";
      };

      # The key this box signs its copy in the folder with. Not rotatable:
      # every other box lists its public half, and a new value would leave
      # them refusing this box until the owner enrolled it again.
      losos.credentials.entries.mesh-config-key = {
        app = "mesh";
        description = "The box's key for the mesh's configuration folder: it signs every configuration this box writes there.";
        format = "hex-32";
        services = [ "lososd" ];
      };

    })

    # The mirror a provision of this mesh runs against, for an operator
    # standing at a netbooted box (`losos-autoprovision` names it so no typed
    # address is needed, and `--mirror` outranks it anyway).
    (lib.mkIf (on && cfg.mirror != null) {
      environment.variables.LOSOS_MESH_CONFIG_URL = cfg.mirror;
    })
  ];
}
