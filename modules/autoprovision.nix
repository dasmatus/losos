# autoprovision, box side (backend/src/autoprovision.rs):
#
# with `losos.autoprovision.enable`, lososd's configuration reconciler
# (backend/src/config_repo.rs) also keeps `/etc/nixos` in step with the mesh's
# configuration mirror: every mesh box runs the same `modules/overrides.nix`,
# and a netbooted machine installs with whatever the mirror holds
# (`losos-ctl provision`).
#
# The mirror is plain git and takes no secret, but nobody's word on it is
# taken unchecked: every push carries the pushing box's Ed25519 signature
# (`backend/src/mesh_sign.rs`, the key is the `mesh-config-key` credential
# below), and a take needs one by a key in `losos.autoprovision.trustedKeys`
# or the box's own, dated neither ahead of the clock nor before what the box
# has, leaving the owner-only settings alone, and then the same gates an
# Apply goes through (`backend/src/losos.rs` `gate_overrides`).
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
  daemonOn = config.losos.backend.package != null;
  on = daemonOn && cfg.enable && cfg.mirror != null;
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
          assertion = cfg.enable -> cfg.mirror != null;
          message =
            "losos.autoprovision.enable needs the mesh's mirror URL in" + " losos.autoprovision.mirror";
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
      # The two fields `backend/src/autoprovision.rs` reads.
      systemd.services.lososd.environment = {
        LOSOS_MESH_CONFIG_URL = cfg.mirror;
        LOSOS_MESH_CONFIG_BOX = cfg.box;
        LOSOS_MESH_TRUSTED_KEYS = lib.concatStringsSep " " cfg.trustedKeys;
        LOSOS_MESH_KEY_FILE = "%d/mesh-config-key";
      };

      # The key this box signs its pushes to the mirror with. Not rotatable:
      # every other box lists its public half, and a new value would leave
      # them refusing this box until the owner enrolled it again.
      losos.credentials.entries.mesh-config-key = {
        app = "mesh";
        description = "The box's key for the mesh's configuration mirror: it signs every configuration this box pushes there.";
        format = "hex-32";
        services = [ "lososd" ];
      };

      # The mirror a provision of this mesh runs against, for an operator
      # standing at a netbooted box (`losos-autoprovision` names it so no typed
      # address is needed, and `--mirror` outranks it anyway).
      environment.variables.LOSOS_MESH_CONFIG_URL = cfg.mirror;
    })
  ];
}
