# A /var that refuses programs, as an installed box's does. A test machine has
# no /persist for modules/hardening/var.nix to act on, so the remount is made
# here.
{ lib, pkgs, ... }:
{
  systemd.services.losos-test-var-noexec = {
    wantedBy = [ "local-fs.target" ];
    before = [ "local-fs.target" ];
    unitConfig = {
      DefaultDependencies = false;
      RequiresMountsFor = "/var";
    };
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = [
        "${lib.getExe' pkgs.util-linux "mount"} --bind /var /var"
        "${lib.getExe' pkgs.util-linux "mount"} -o remount,bind,nosuid,nodev,noexec /var"
      ];
    };
  };
}
