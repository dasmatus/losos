# The edge gateway: a losos edge preset for a machine that sits on a LAN
# beside the boxes and needs no provisioning before it is useful
# (handbook/docs/in-depth/edge-federation.md, "Delivery").
#
# `losos.edgeGateway.appliance.enable` turns the edge module into the gateway: it
# advertises itself on the LAN, enrols any box that finds it trust-on-first-use
# (so a box installed from the stock ISO is published through it within a
# minute of booting), and relays those boxes to a hub, an official edge, as
# soon as its owner has entered the hub's tenant row on the manage page. The
# uplink is read from a runtime file, which is what lets one disk image serve
# every site: the image carries no secret and no site name.
#
# Like the appliance, the gateway has no shell: no console login, no SSH, no
# root password. Its screen shows where its web UI is (`<lan.url>/manage/`) and
# the code that sets it up there (edge-gateway-screen.nix). Everything its owner does happens on that
# page (edge/registrar/src/server/manage/gateway.rs): the owner's signed
# settings, the hub, the secondary cluster, forgetting a box that left.
#
# `flake.nix` builds it two ways: `nixosConfigurations.edge-gateway` plus the
# QCOW2 in nix/disk-images.nix (`nix build .#losos-disk-edge-qcow2`, attached
# to every tagged release), and `nixosModules.edge` for an existing NixOS
# machine, which imports this file and sets the one option. The option takes
# that machine's logins away too: run the plain edge (`losos.edgeGateway.enable`)
# on a machine that should keep them.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.edgeGateway.appliance;
  edge = config.losos.edgeGateway;

  # Runtime state the gateway owns: the uplink the owner entered on the
  # manage page, with the hub's tokens beside it.
  stateDir = "/var/lib/losos-edge";
  uplinkJson = "${stateDir}/uplink.json";
  uplinkTunnel = "/etc/losos-tunnel/uplink.json";

in
{
  # What tty1 shows instead of a login prompt.
  imports = [ ./edge-gateway-screen.nix ];

  config = lib.mkIf cfg.enable {
    losos.edgeGateway = {
      enable = true;
      lan.advertise = lib.mkDefault true;
      lan.openEnrolment = lib.mkDefault true;
      manage.enable = lib.mkDefault true;
      signIn.enable = lib.mkDefault true;
      passport.enable = lib.mkDefault true;
      uplink.enable = lib.mkDefault true;
      uplink.configFile = lib.mkDefault uplinkJson;
      secondary.enable = lib.mkDefault true;
      # It manages its network's Swarm (modules/edge-open-swarm.nix).
      cluster.enable = lib.mkDefault true;
      cluster.openJoin = lib.mkDefault true;
      # Traefik's ACME needs a public name this machine does not have; the
      # failure is logged and the LAN routes work regardless, as in the LAN
      # demo. The address is a placeholder for an account that is never made.
      acmeEmail = lib.mkDefault "gateway@losos.cfd";
    };

    # ── The gateway's own state ──────────────────────────────────────────
    # Where the manage page keeps the uplink, its token and the hub's pin. Nothing in it is made in advance: the tunnel's certificate is the
    # tunnel server's own, and the hub's pin is fetched on first contact.
    systemd.tmpfiles.rules = [ "d ${stateDir} 0700 root root - -" ];

    # ── No shell ─────────────────────────────────────────────────────────
    # No login prompt on any terminal, serial line or container console,
    # no SSH, and a root account with no password: the manage page is the
    # only way in. The emergency and rescue shells go too, so a failed boot
    # is fixed by the image, not by hand.
    systemd.services."getty@".enable = false;
    systemd.services."autovt@".enable = false;
    systemd.services."serial-getty@".enable = false;
    systemd.services."container-getty@".enable = false;
    services.logind.settings.Login = {
      NAutoVTs = "0";
      ReserveVT = "0";
    };
    services.openssh.enable = false;
    users.mutableUsers = lib.mkDefault false;
    users.users.root.hashedPassword = "!";
    # Locked out on purpose: the manage page is the way in.
    users.allowNoPasswordLogin = true;
    systemd.enableEmergencyMode = false;
    boot.initrd.systemd.emergencyAccess = false;
    boot.kernel.sysctl."kernel.sysrq" = lib.mkDefault 0;

    # The manage page writes the uplink; the tunnel follows it. A hub that
    # changed under a running tunnel needs a restart (its pinned certificate
    # went with the old row), and a cleared uplink stops it.
    systemd.paths.losos-edge-uplink-changed = {
      description = "follow the uplink the manage page writes";
      wantedBy = [ "multi-user.target" ];
      pathConfig.PathChanged = stateDir;
    };
    systemd.services.losos-edge-uplink-changed = {
      description = "restart or stop the uplink tunnel after the manage page changed it";
      serviceConfig.Type = "oneshot";
      path = [ pkgs.systemd ];
      script = ''
        if [ -s ${uplinkJson} ]; then
          systemctl try-restart losos-tunnel-uplink.service
        else
          rm -f ${uplinkTunnel}
          systemctl stop losos-tunnel-uplink.service
        fi
      '';
    };

    # Resolve the boxes' `.local` names on the gateway itself, even with
    # lan.advertise turned off (modules/mdns.nix).
    losos.mdns.enable = true;
  };
}
