# The sources this configuration is evaluated from, kept with the system.
#
# A rebuild evaluates /etc/nixos, which reads every flake input's source.
# The installer leaves them all in the store, but only nixpkgs is part of
# the system (nixpkgs' own flake registry entry holds it), so the 04:30
# clean-up (modules/updates.nix) deleted the others and every rebuild after
# it fetched them again. Without internet it failed: "Failed to fetch git
# repository". Here each generation holds the sources it was built from.
{ self, pkgs, ... }:

{
  system.extraDependencies = (import ../nix/offline-flake.nix { inherit self pkgs; }).inputSources;
}
