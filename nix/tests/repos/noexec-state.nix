# LosOS Repos's state directory on a mount nothing can be run from, for
# nix/tests/repos.nix: the server and its git hook must not need it.
{
  fsType = "tmpfs";
  device = "tmpfs";
  options = [
    "mode=0755"
    "nosuid"
    "nodev"
    "noexec"
  ];
}
