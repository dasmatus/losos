# The programs losos-project/common builds for both LosOS and LosOS Desktop,
# at the commit flake.lock pins (nix/common.nix).
{ pkgs }:
let
  common = import ./common.nix;
in
{
  # The Rust rules and Clippy's lints: `cargo losos-rules`.
  cargo-losos-rules = pkgs.callPackage "${common}/nix/cargo-losos-rules.nix" { };
  # The binary cache read from GHCR (modules/cache.nix).
  losos-ghcr-cache = pkgs.callPackage "${common}/nix/ghcr-cache.nix" { };
}
