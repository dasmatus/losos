# losos.docker: rootless Docker, one daemon per account (modules/docker.nix),
# and LosOS's Docker Swarm mesh cluster layer. Imported by options-split.nix.
{ lib, ... }:
{
  imports = [
    ./docker.nix
    ./volumes.nix
    ./swarm-drain.nix
    ./docker/swarm-move.nix
    ./docker/apparmor.nix
    ./docker/machines.nix
    ./docker/lock.nix
    ./docker/storage.nix
    ./docker/swarm-net.nix
    ./docker/ports.nix
    ./docker/swarm-off.nix
    ./docker/swarm-side.nix
    ./docker/gateway-join.nix
    ./docker/storage-pool.nix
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
    mesh = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Run docker-mesh, the daemon that holds the mesh Swarm and nothing
        else, so whoever manages that Swarm reaches none of the accounts'
        data. On by itself while losos.cluster.enable or losos.sharingLocally; an
        edge sets it.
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
        takes part in a Swarm. Null leaves it off.
      '';
    };
  };

  options.lososInternal.apparmor = lib.mkOption {
    type = lib.types.bool;
    default = true;
    internal = true;
    description = "AppArmor, for the containers above all. Only a VM test turns it off.";
  };
}
