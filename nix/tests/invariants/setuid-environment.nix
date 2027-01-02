# ../invariants.nix for what a setuid program may take from whoever starts it.
# The box and the edge gateway use the same nixpkgs, so this speaks for both.
#
# CVE-2026-136270: glibc before 2.44-98 lets OUTPUT_CHARSET through to setuid
# programs, and with it any local user becomes root. Until glibc is fixed, the
# wrapper NixOS starts them through removes the variable. nixpkgs drops that
# line once its glibc no longer needs it; the two must not miss each other.
# nix/tests/hardening/surface.py runs a wrapped program to see it work.
{ lib, pkgs, must }:

let
  wrapper = builtins.readFile "${pkgs.path}/nixos/modules/security/wrappers/wrapper.c";
  glibc = pkgs.glibc.version;
in
assert must (lib.hasInfix ''"OUTPUT_CHARSET\0"'' wrapper || lib.versionAtLeast glibc "2.44-98")
  "glibc ${glibc} passes OUTPUT_CHARSET to setuid programs and the wrapper no longer removes it: any local user becomes root (CVE-2026-136270)";
true
