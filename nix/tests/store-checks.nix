# The tests of the Store and of where apps keep their files, merged into the flake's checks. Run one with
# `nix build .#checks.x86_64-linux.<name>`.
{ pkgs, lososPkgs }:
{
  # The store's sync worker (modules/store/sync.nix), no VM, then a service
  # on docker-notshared in a VM (nix/tests/store-docker.nix).
  losos-store-quadlets = import ./store-quadlets.nix { inherit pkgs; };
  losos-store-docker = import ./store-docker.nix { inherit pkgs; };
  # An administrator's own Compose file of a service, no VM.
  losos-store-own-compose = import ./store-own-compose.nix { inherit pkgs; lososCtl = lososPkgs.losos-ctl; };
  # That every install and every removal starts that worker.
  losos-store-watch = import ./store-watch.nix { inherit pkgs; };
  # The Store: its gate on add-ons, its pages, and what runs on the box.
  losos-store-gate = import ./store-gate.nix { inherit pkgs; };
  losos-store-pages = import ./store-pages.nix { inherit pkgs lososPkgs; };
  losos-deployed = import ./deployed.nix { inherit pkgs lososPkgs; };
  # Three boxes: the apps' files in the pool, and home again.
  losos-app-pool = import ./app-pool.nix { inherit pkgs; };
  # Repairing an app that does not start with OpenCode, against stand-ins
  # for its models and the registries (nix/tests/repair.nix).
  losos-repair = import ./repair.nix { inherit pkgs lososPkgs; };
}
