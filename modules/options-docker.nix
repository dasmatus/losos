# losos.docker: rootless Docker, one daemon per account (modules/docker.nix).
# Imported by modules/options-split.nix, beside the options it reads.
{ lib, ... }:
{
  imports = [ ./docker.nix ];

  options.losos.docker = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Run rootless Docker for the box's accounts: one daemon per account,
        as its own homeless user docker-notshared, docker-shared or
        docker-kindashared, whose socket only root (lososd) opens. The shared
        and kindashared daemons run only while that side of the box is live.
      '';
    };
  };
}
