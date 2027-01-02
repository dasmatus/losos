# An edge gateway installs the new PCs of its network
# (`losos.edgeGateway.netboot`). It hands images out the way a DHCP server
# hands out addresses:
#
#   * while an admin has the switch on the manage page on, the registrar
#     broadcasts a DISCOVER and the boxes offer an install image with their
#     settings (modules/netboot-offer.nix);
#   * dnsmasq here answers a PC that asks its network for something to boot.
#     It answers beside the network's own DHCP server, which keeps handing out
#     the addresses, and sends the small program of nix/netboot-loader.nix;
#   * that program asks the registrar, which sends the PC to a box's image. A
#     PC with empty disks installs at once; one whose disks hold data waits
#     until an admin accepts it.
#
# The switch is a file the registrar makes and removes, so nothing answers
# PCs while it is off. Imported by modules/edge.nix.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  on = cfg.enable && cfg.netboot.enable;
  marker = "/run/losos-netboot/open";
  loader = import ../nix/netboot-loader.nix {
    inherit pkgs;
    port = cfg.registrarApiPort;
  };
  # What dnsmasq may hand out, and nothing beside it.
  files = pkgs.runCommand "losos-netboot-loader" { } ''
    mkdir $out
    cp ${loader}/undionly.kpxe ${loader}/snponly.efi $out/
  '';
  responder = pkgs.writeShellApplication {
    name = "losos-netboot-responder";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.dnsmasq
      pkgs.iproute2
      pkgs.jq
    ];
    text = ''
      # The private networks this edge is on, a card and an address a line.
      # Bridges and tunnels are no cards.
      networks() {
        ip -4 -j address show scope global up | jq -r '
          .[] | .ifname as $card | .addr_info[] | .local
          | select(test("^(10\\.|192\\.168\\.|172\\.(1[6-9]|2[0-9]|3[01])\\.)"))
          | "\($card) \(.)"' |
          while read -r card address; do
            if [ -e "/sys/class/net/$card/device" ]; then echo "$card $address"; fi
          done
      }
      here=$(networks)
      if [ -z "$here" ]; then
        echo "this edge is on no private network yet"
        exit 1
      fi
      on=()
      while read -r card address; do
        echo "answering new PCs on $card as $address"
        on+=("--interface=$card" "--dhcp-range=$address,proxy")
      done <<<"$here"
      dnsmasq --keep-in-foreground --conf-file=/dev/null --pid-file= \
        --log-facility=- --log-dhcp --port=0 --leasefile-ro \
        "''${on[@]}" --except-interface=lo --bind-dynamic --dhcp-no-override \
        --enable-tftp --tftp-root=${files} --tftp-no-fail \
        --pxe-service=x86PC,LosOS,undionly.kpxe \
        --pxe-service=BC_EFI,LosOS,snponly.efi \
        --pxe-service=X86-64_EFI,LosOS,snponly.efi &
      # Until the switch goes off or the edge gets another address: the path
      # unit starts this again while the switch is on.
      while [ -e ${marker} ] && [ "$(networks)" = "$here" ]; do
        if ! kill -0 $! 2>/dev/null; then
          wait $!
          exit 1
        fi
        sleep 2
      done
      kill $! 2>/dev/null || true
      wait || true
    '';
  };
in
{
  options.losos.edgeGateway.netboot.enable = lib.mkOption {
    type = lib.types.bool;
    # An edge without modules/edge-gateway.nix has no such option.
    default = cfg.appliance.enable or false;
    defaultText = lib.literalMD "on in the edge gateway image, off elsewhere";
    description = ''
      Let an admin of this edge install new PCs over the network: the manage
      page gets New PCs, and while its switch is on, a PC on this network that
      boots from the network installs LosOS with the settings of the boxes
      there. A PC with empty disks installs by itself, one whose disks hold
      data waits until an admin accepts it. Meant for a gateway at home or in
      an office, whose image has it on, and never for an
      edge on the internet.
    '';
  };

  config = lib.mkIf on {
    assertions = [
      {
        assertion = cfg.manage.enable && cfg.lan.openEnrolment;
        message = ''
          losos.edgeGateway.netboot.enable requires losos.edgeGateway.manage.enable,
          whose page has the switch, and losos.edgeGateway.lan.openEnrolment:
          the boxes of the network enrol by themselves before they offer.
        '';
      }
    ];

    lososInternal.registrarArgs = [
      "--netboot-marker"
      marker
    ];
    systemd.tmpfiles.rules = [ "d /run/losos-netboot 0755 root root - -" ];
    systemd.services.losos-registrar.after = [ "systemd-tmpfiles-setup.service" ];

    systemd.paths.losos-netboot-responder = {
      description = "Answer new PCs while the switch on the manage page is on";
      wantedBy = [ "multi-user.target" ];
      pathConfig.PathExists = marker;
    };
    systemd.services.losos-netboot-responder = {
      description = "Answer PCs that boot from the network";
      # No start limit: the network may come up long after the switch.
      startLimitIntervalSec = 0;
      serviceConfig = {
        ExecStart = lib.getExe responder;
        Restart = "on-failure";
        RestartSec = 5;
        DynamicUser = true;
        # DHCP and TFTP ports, and answers to a PC that has no address yet.
        AmbientCapabilities = [
          "CAP_NET_BIND_SERVICE"
          "CAP_NET_RAW"
          "CAP_NET_ADMIN"
        ];
        CapabilityBoundingSet = [
          "CAP_NET_BIND_SERVICE"
          "CAP_NET_RAW"
          "CAP_NET_ADMIN"
        ];
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          "AF_NETLINK"
          "AF_PACKET"
          "AF_UNIX"
        ];
      };
    };

    # DHCP, TFTP, and the port a PC asks for its boot file on.
    networking.firewall.allowedUDPPorts = [
      67
      69
      4011
    ];
  };
}
