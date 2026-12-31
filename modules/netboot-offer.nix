# A box's half of installing new PCs over the network. An edge gateway of the
# box's network broadcasts a DISCOVER (modules/edge-netboot.nix), and the box
# answers it (`losos-ctl offer-image`, backend/src/provision/offer.rs):
#
#   * it builds the install image, `nixosConfigurations.netboot` of its own
#     /etc/nixos, and keeps it until that tree changes;
#   * it hands the edge its settings (modules/overrides.nix without what says
#     which box this is), signed with its mesh-config-key;
#   * nginx serves the kernel and the initrd to the PCs of the network.
#
# Every box that shares with its network's gateways does this, and every box
# that keeps its settings in step with the mesh (losos.autoprovision.enable).
#
# The image is the same for everyone and holds no secret. The settings hold
# none either, and go only to the edge the box already uses.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.autoprovision;
  edge = config.losos.edgeGateway;
  on = config.lososInternal.offersImage;
  # Discover::port, backend/gateway-core/src/installs/offer.rs.
  port = 4793;
  note = "/run/losos/swarm-gateway.env";
in
{
  options.lososInternal.offersImage = lib.mkOption {
    type = lib.types.bool;
    internal = true;
    readOnly = true;
    default =
      config.losos.backend.package != null
      && (cfg.enable || config.losos.sharingLocally)
      && !config.losos.edgeless;
    description = "Whether this box offers new PCs its install image.";
  };

  options.lososInternal.netbootImage = lib.mkOption {
    type = lib.types.nullOr lib.types.package;
    internal = true;
    default = null;
    description = "An image made in advance, which the box then never builds itself.";
  };

  config = lib.mkIf on {
    # lososd notes the gateway it found there (backend/src/docker/gateway_note.rs).
    systemd.services.lososd.environment.LOSOS_SWARM_GATEWAY_NOTE = note;
    systemd.tmpfiles.rules = [ "d /run/losos 0755 root root -" ];

    losos.credentials.entries.mesh-config-key.services = [ "losos-netboot-offer" ];

    networking.firewall.allowedUDPPorts = [ port ];

    systemd.sockets.losos-netboot-offer = {
      description = "Hear an edge that looks for boxes to install new PCs from";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenDatagram = "0.0.0.0:${toString port}";
        # Packets of anyone on the network land here: slow down, never stop.
        PollLimitIntervalSec = 10;
        PollLimitBurst = 2;
      };
    };

    systemd.services.losos-netboot-offer = {
      description = "Prepare the image that installs new PCs, and offer it to the edge";
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      startLimitIntervalSec = 0;
      environment = {
        HOME = "/var/lib/losos-netboot";
        LOSOS_SWARM_GATEWAY_NOTE = note;
        LOSOS_NETBOOT_BOX = edge.applianceId;
        LOSOS_NETBOOT_HOSTNAME = edge.hostname;
        LOSOS_NETBOOT_TOKEN_FILE = toString edge.tokenFile;
        LOSOS_MESH_KEY_FILE = "%d/mesh-config-key";
      }
      // lib.optionalAttrs (config.lososInternal.netbootImage != null) {
        LOSOS_NETBOOT_IMAGE = "${config.lososInternal.netbootImage}";
      };
      path = [
        config.nix.package
        pkgs.coreutils
        pkgs.curl
        pkgs.git
      ];
      # The secret the box registers with, made here if it never used an edge.
      preStart = ''
        token=${lib.escapeShellArg (toString edge.tokenFile)}
        if [ ! -s "$token" ]; then
          install -d -m 0700 "$(dirname "$token")"
          head -c 32 /dev/urandom | od -An -vtx1 | tr -d ' \n' >"$token.netboot"
          sync "$token.netboot"
          ln "$token.netboot" "$token" 2>/dev/null || true
          rm -f "$token.netboot"
        fi
      '';
      serviceConfig = {
        Type = "oneshot";
        ExecStart = "${config.losos.backend.package}/bin/losos-ctl offer-image";
        StandardInput = "socket";
        StandardOutput = "journal";
        StandardError = "journal";
        StateDirectory = "losos-netboot";
        # Building the image can take a while on a small box, and the box's
        # own work goes first.
        TimeoutStartSec = "infinity";
        Nice = 19;
        IOSchedulingClass = "idle";
        UMask = "0077";
        PrivateTmp = true;
        ProtectHome = true;
        NoNewPrivileges = true;
      };
    };

    # The two files a PC loads, by the store name of the image and by nothing
    # else in the store.
    services.nginx.virtualHosts."losos-front".locations."~ \"^/netboot/([a-z0-9]{32}-losos-netboot)/(bzImage|initrd)$\"" =
      {
        extraConfig = ''
          ${import ./lan-only.nix}
          alias /nix/store/$1/$2;
          default_type application/octet-stream;
        '';
      };
  };
}
