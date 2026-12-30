# The VM tests of a rebuild that goes wrong, merged into the flake's checks.
# Run one with `nix build .#checks.x86_64-linux.<name>`.
{ pkgs }:
{
  # Why a rebuild failed, and a damaged /etc/nixos (nix/tests/rebuild-output.nix).
  losos-rebuild-output = import ./rebuild-output.nix { inherit pkgs; };
  # The Nix store after a power cut (nix/tests/store-power-cut.nix).
  losos-store-power-cut = import ./store-power-cut.nix { inherit pkgs; };
}
