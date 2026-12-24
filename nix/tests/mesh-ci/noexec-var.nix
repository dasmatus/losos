# modules/ci.nix on a box whose /var refuses programs, as an installed one's
# does. A test machine has no /persist for modules/hardening/var.nix to act
# on, so its remount is made here; the exception for the job folder is that
# module's own.
{ lib, pkgs, ... }:
{
  imports = [
    ../../../modules/ci.nix
    ../../../modules/hardening/var.nix
  ];

  systemd.services.losos-test-var-noexec = {
    wantedBy = [ "local-fs.target" ];
    # The bind leaves out what is mounted below /var, so the job folder's own
    # mount has to come after it.
    before = [
      "local-fs.target"
      "var-lib-losos\\x2dci\\x2drunner-jobs.mount"
    ];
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
