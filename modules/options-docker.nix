# losos.docker: rootless Docker, one daemon per account (modules/docker.nix),
# and LosOS's Docker Swarm mesh cluster layer. Imported by options-split.nix.
{ lib, ... }:
{
  imports = [
    ./docker.nix
    ./volumes.nix
  ];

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
    kvm = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Where the box has /dev/kvm, start each container as a small KVM
        virtual machine of its own (crun's krun runtime, libkrun) instead of
        with runc. A box without /dev/kvm uses runc either way.
      '';
    };
    volumes.package = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      description = ''
        The losos-volumes service: Docker's volume driver `losos`, whose
        volumes have copies on several paired boxes. It runs while the box
        is in the mesh. Null leaves it off.
      '';
    };
  };
}
