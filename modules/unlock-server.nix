# Settings, Security, "Open the disk only at home": a Tang server chosen on a
# box that is already installed. The option is one line of overrides.nix; what
# it does at boot is losos.tpm.tang (network-unlock.nix), as if the installer
# had been given the server.
#
# lososd seals the disk key to the server before it writes the line
# (backend/src/unlock_server.rs, `losos-disk-key seal`), since the rebuild
# copies the sealed key into the initrd. The TPM2's own key slot stays until a
# boot has opened the disk through the server (losos-forget-chip,
# network-unlock.nix), so a server that never answers locks nobody out.
#
# The line can also go without lososd: a factory reset, a rollback. So the way
# back is a unit here, on any box that opens its disk with the chip alone: no
# TPM2 slot, and it makes one from the key file inside /persist.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  server = config.losos.tpm.unlockServer;
  parts = lib.splitString "#" server;
  fromSetting = {
    url = builtins.head parts;
    thumbprint = lib.last parts;
  };
  installed = builtins.filter (
    t: server == null || t.url != fromSetting.url || t.thumbprint != fromSetting.thumbprint
  ) config.losos.tpm.tang;
  tool = "${import ./disk-key.nix { inherit pkgs; }}/bin/losos-disk-key";
in
{
  options.losos.tpm.unlockServer = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.strMatching "https?://[^[:space:]\"'$`\\#]+#[A-Za-z0-9_-]{20,}"
    );
    default = null;
    example = "http://192.168.1.1:7500#x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";
    # Not a row on the Advanced pane: the disk key has to be sealed first,
    # which the Security pane does.
    visible = false;
    description = ''
      The Tang server, as URL#THUMBPRINT, this box asks at every start beside
      its TPM2 before the disk opens. Set it on Settings, Security, which seals
      the disk key to the server first; a line written by hand opens nothing.
    '';
  };

  config = lib.mkMerge [
    {
      assertions = [
        {
          assertion = server == null || installed == [ ];
          message = "losos.tpm.unlockServer: this box was installed with a Tang server of its own (losos.tpm.tang).";
        }
      ];
      losos.tpm.tang = lib.mkIf (server != null) [ fromSetting ];
    }
    (lib.mkIf (config.losos.tpm.enable && config.losos.backend.package != null) {
      systemd.services.lososd.environment = {
        LOSOS_DISK_KEY = tool;
        LOSOS_INSTALLED_TANG = lib.concatMapStringsSep " " (t: t.url) installed;
      };
    })
    (lib.mkIf (config.losos.tpm.enable && config.losos.tpm.tang == [ ]) {
      systemd.services.losos-chip-key = {
        description = "Make sure the TPM2 opens the disk";
        wantedBy = [ "multi-user.target" ];
        unitConfig.ConditionPathExists = [
          "/dev/persist-vg/persist"
          "/etc/keys/persist-keyfile"
        ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = "${tool} chip";
        };
      };
    })
  ];
}
