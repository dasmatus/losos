# The T3 Code machine (modules/t3code.nix): a virtual machine that runs the
# agents of the T3 Code on the box's edge. Imported by modules/options-split.nix.
{ lib, ... }:
let
  number =
    from: to: default: description:
    lib.mkOption {
      type = lib.types.ints.between from to;
      inherit default description;
    };
in
{
  imports = [ ./t3code.nix ];

  options.losos.t3code = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Run agents for T3 Code, a web and phone app for coding agents, in a
        virtual machine on this box. T3 Code itself runs on the box's edge,
        where you sign in once for all your boxes, and each new agent starts
        on the least busy of them. Turning it on needs an edge gateway in
        reach, and its operator has to list this box. Takes effect only while
        losos.vms.host and losos.sharingMyStorage are on and the box is in
        the mesh. Whoever runs the edge can start programs in the machine and
        sees the projects in it, but not this box.
      '';
    };
    cpu = number 1 16 2 "The processors the T3 Code machine has.";
    memoryMiB = number 1024 65536 2048 "The memory the T3 Code machine has, in MiB.";
    diskGiB = number 10 512 20 ''
      The disk of the T3 Code machine, in GiB, all of it taken from this box
      when the machine first starts. That start needs twice as much free,
      and 8 GiB more. Once made, the disk keeps its size.
    '';
  };

  options.lososInternal.t3code = {
    worker = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      internal = true;
      description = "losos-t3-worker, linked statically, for the machines' disk of tools; null leaves it out.";
    };
    image = lib.mkOption {
      type = lib.types.str;
      default = "https://cloud-images.ubuntu.com/releases/resolute/release/ubuntu-26.04-server-cloudimg-amd64.img";
      internal = true;
      description = "The cloud image a T3 Code machine's disk is made from; a test names a smaller one.";
    };
    emulate = lib.mkOption {
      type = lib.types.bool;
      default = false;
      internal = true;
      description = "Run the machines in software, for a test without KVM.";
    };
    extraRunArgs = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      internal = true;
      description = "More arguments of `docker run`, such as a test's certificate authority.";
    };
  };
}
