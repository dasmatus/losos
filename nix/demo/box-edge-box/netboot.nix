# New PCs in the box, edge, box demo: a PC is plugged into the network of the
# boxes and switched on, and it installs itself (modules/edge-netboot.nix,
# modules/netboot-offer.nix, nix/netboot-loader.nix, `losos-ctl provision`).
# It is a check: `checks.losos-box-edge-box-netboot`.
#
#   * `boxa`, `boxb`, `edge`: the demo's own machines (machines.nix). The
#     boxes' image is made in advance (netboot-medium.nix), the rest is real;
#   * `router`: the network's DHCP server, which knows nothing of any of this,
#     and the Git repository the installer clones;
#   * a UEFI PC with an empty disk, and a BIOS PC with a system on its disk.
#     Both look to the network first, then to the disk.
#
# The demo (netboot.py), in order:
#   1. new PCs are off: nothing answers a PC, and it starts its own disk;
#   2. switched on, the edge's DISCOVER brings both boxes' offers;
#   3. the PC with an empty disk is switched on and starts to install with a
#      box's settings and trust, with nobody at a page;
#   4. the next network boot of that PC goes to its own disk;
#   5. the PC with a system on it waits, writes nothing, and starts its own
#      system; once accepted it installs too.
#
# What the install does to the disk after that is nix/tests/iso-install.nix.
# LOSOS_RECORD_DIR works as in demo.nix: `bun record-driver.ts
# losos-box-edge-box-netboot` photographs the edge's New PCs page.
{
  pkgs,
  common,
  lososPkgs ? import ../../packages.nix { inherit pkgs; },
}:
let
  inherit (pkgs) lib;
  machines = import ./machines.nix { inherit pkgs lososPkgs; };
  medium = import ./netboot-medium.nix {
    inherit pkgs lososPkgs common;
    flakeUrl = "git://192.168.77.4/losos.git";
  };

  # The part of the tree the installer touches before it formats a disk.
  repository =
    pkgs.runCommand "losos-repository" { nativeBuildInputs = [ pkgs.git ]; }
      ''
        export HOME=$TMPDIR
        mkdir -p tree/modules
        cd tree
        echo '{ outputs = _: { }; }' > flake.nix
        printf '{ ... }:\n\n{\n}\n' > modules/overrides.nix
        git init -q -b main
        git add -A
        git -c user.name=t -c user.email=t@example.test commit -qm tree
        mkdir $out
        git clone -q --bare . $out/losos.git
      '';

  box = name: {
    imports = [
      (machines.box name)
      ../../tests/patient.nix
      ../../../modules/credentials.nix
      ../../../modules/config-repo.nix
      ../../../modules/hivemind.nix
      ../../../modules/autoprovision.nix
    ];
    losos = {
      tpm.enable = false;
      configRepo.enable = false;
      sharingLocally = true;
      hivemind.enable = false;
    };
    lososInternal.netbootImage = medium;
    # The settings the box has, and hands to a new PC without its own name.
    systemd.services.config-tree = {
      wantedBy = [ "multi-user.target" ];
      before = [ "lososd.service" ];
      serviceConfig.Type = "oneshot";
      script = ''
        mkdir -p /etc/nixos/modules
        printf '{ ... }:\n\n{\n  losos.hostName = "${name}";\n  losos.sharingLocally = true;\n  losos.cloud.enable = false;\n}\n' \
          > /etc/nixos/modules/overrides.nix
      '';
    };
  };
in
pkgs.testers.nixosTest {
  name = "losos-box-edge-box-netboot";
  globalTimeout = 4 * 3600;

  nodes = {
    boxa = box "boxa";
    boxb = box "boxb";
    edge.imports = [
      machines.edge
      ../../tests/patient.nix
    ];
    router = {
      imports = [ ../../tests/patient.nix ];
      networking.firewall.enable = false;
      services.dnsmasq = {
        enable = true;
        settings = {
          port = 0;
          interface = "eth1";
          dhcp-range = "192.168.77.100,192.168.77.150,1h";
          dhcp-authoritative = true;
        };
      };
      services.gitDaemon = {
        enable = true;
        exportAll = true;
        basePath = "${repository}";
      };
      # The repository belongs to root and the server runs as `git`.
      programs.git.enable = true;
      programs.git.config.safe.directory = "*";
      virtualisation = {
        memorySize = 512;
        inherit (machines) vlans;
      };
    };
  };

  testScript = ''
    qemu = "${pkgs.qemu_test}/bin"
    ovmf = "${pkgs.OVMFFull.firmware}"
    ovmf_vars = "${pkgs.OVMFFull.variables}"
  ''
  + builtins.readFile ../../tests/patient-boot.py
  + builtins.readFile ./hooks.py
  + builtins.readFile ./netboot.py;
}
