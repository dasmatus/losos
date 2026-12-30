# Every flake input's source belongs to the installed system
# (modules/flake-sources.nix), so the nightly clean-up leaves a box able to
# rebuild without internet, and no power cut empties one in the store
# (modules/durable-store.nix).
{
  lib,
  config,
  must,
  self,
  pkgs,
}:
let
  inherit (import ../../offline-flake.nix { inherit self pkgs; }) inputSources;
  kept = map toString config.system.extraDependencies;
  lost = lib.filter (source: !lib.elem (toString source) kept) inputSources;
in
assert must (inputSources != [ ] && lost == [ ])
  "the installed system does not hold these flake input sources: ${toString lost}. The 04:30 clean-up deletes them and an Apply without internet then fails to fetch them";
assert must config.nix.settings.fsync-store-paths
  "nix.settings.fsync-store-paths is off: a power cut during a rebuild leaves empty files in the store under valid paths, and later rebuilds that read them fail";
true
