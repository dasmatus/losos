# Setuid root programs the box has no use for. Nobody can log in, so nobody
# can run sudo or passwd on purpose; a compromised service could.
#
# newuidmap and newgidmap stay: rootless Docker and Podman cannot start
# without them. So do mount and umount, and unix_chkpwd, which PAM calls.
{ lib, config, ... }:

lib.mkIf config.losos.hardening.enable {
  security.sudo.enable = false;

  # Root still finds su and passwd on PATH, without the setuid bit.
  security.wrappers =
    lib.genAttrs
      [
        "su"
        "sg"
        "newgrp"
        "chsh"
        "passwd"
        "mount.cifs"
      ]
      (_: {
        enable = false;
      });
}
