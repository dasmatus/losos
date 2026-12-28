# modules/ci.nix on a box whose /var refuses programs, as an installed one's
# does. The exception for the job folder is modules/hardening/var.nix's own.
_: {
  imports = [
    ../noexec-var.nix
    ../../../modules/ci.nix
    ../../../modules/hardening/var.nix
  ];

  # The bind leaves out what is mounted below /var, so the job folder's own
  # mount has to come after it.
  systemd.services.losos-test-var-noexec.before = [
    "var-lib-losos\\x2dci\\x2drunner-jobs.mount"
  ];
}
