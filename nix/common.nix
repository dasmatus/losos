# losos-project/common's tree at the rev flake.lock pins: the flake input
# `common`, for the files that are imported by path without the flake's
# arguments (nix/packages.nix, which the VM tests import directly, and the
# modules that import common's NixOS modules themselves). It is the same
# store path as the input, so a module of common's imported both ways is
# imported once: the module system keys a path import by its path.
#
# Read by its NAR hash, not with fetchTree: a fixed-output fetch is taken
# from the store when the input is already there, so the installer's
# offline evaluation finds it, where fetchTree would clone from GitHub.
let
  lock = builtins.fromJSON (builtins.readFile ../flake.lock);
  locked = lock.nodes.common.locked;
in
builtins.fetchTarball {
  name = "source";
  url = "${locked.url}/archive/${locked.rev}.tar.gz";
  sha256 = locked.narHash;
}
