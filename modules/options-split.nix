# The option sets kept in files of their own, so modules/options.nix does
# not grow: each one sits beside the module that reads it.
# Imported by modules/options.nix.
{ lib, ... }:
{
  imports = [
    ./options-ai.nix
    ./options-app-pool.nix
    ./options-docker.nix
    ./only-show-in.nix
    ./options-installer.nix
    ./options-chat-gifs.nix
    ./options-identity-rqlite.nix
    ./options-retired.nix
    ./options-repair.nix
    ./options-t3code.nix
    ./apps/internal-options.nix
    # LosOS Login is the box's own service now; Authelia is gone.
    (lib.mkRemovedOptionModule [
      "losos"
      "identity"
      "engine"
    ] "LosOS Login is the box's only sign-in now (modules/login.nix); drop this setting.")
    (lib.mkRemovedOptionModule [
      "losos"
      "edgeGateway"
      "vms"
      "hostPath"
    ] "A machine keeps its disk in a Docker volume on the box that hosts it; drop this setting.")
  ];
}
