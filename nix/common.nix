# losos-project/common's tree at the rev flake.lock pins: the flake input
# `common`, for the files that are imported by path without the flake's
# arguments (nix/packages.nix, which the VM tests import directly, and the
# modules that import common's NixOS modules themselves). It is the same
# store path as the input, so a module of common's imported both ways is
# imported once: the module system keys a path import by its path.
let
  lock = builtins.fromJSON (builtins.readFile ../flake.lock);
in
builtins.fetchTree lock.nodes.common.locked
