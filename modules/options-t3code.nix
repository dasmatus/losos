# T3 Code machines (modules/t3code.nix): virtual machines of the owner's own
# that run `npx t3 connect`. Imported by modules/options-split.nix.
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
        Run T3 Code, a web and phone app for coding agents, in virtual
        machines on this box. Each machine signs in to T3 Connect with a code
        shown on the Machines page. Turning it on needs an edge gateway in
        reach. Takes effect only while losos.vms.host and
        losos.sharingMyStorage are on and the box is in the mesh. A machine
        reaches the internet, but not this box or the home network.
      '';
    };
    machines = number 1 16 1 ''
      How many T3 Code machines run, each with a sign-in and a disk of its
      own. A lower number stops the last ones and keeps their disks.
    '';
    cpu = number 1 16 2 "The processors each T3 Code machine has.";
    memoryMiB = number 1024 65536 2048 "The memory each T3 Code machine has, in MiB.";
    diskGiB = number 10 512 20 ''
      The disk of a new T3 Code machine, in GiB, all of it taken from this
      box when the machine first starts. That start needs twice as much
      free, and 8 GiB more. A machine that has its disk keeps that size.
    '';
  };

  options.lososInternal.t3code = {
    image = lib.mkOption {
      type = lib.types.str;
      default = "https://cloud.debian.org/images/cloud/trixie/latest/debian-13-generic-amd64.qcow2";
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
