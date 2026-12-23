# The installer's read-only browser watcher: while the autorun install runs,
# losos-install serves its progress and the admin UI at
# http://losos-installer.local/install/ on the LAN, and advertises the address
# over mDNS (modules/mdns.nix) so no installer host is baked in. The UI bundle
# is the same admin-ui/app build the installed box carries.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.installer;
in
{
  imports = [ ./mdns.nix ];

  options.losos.installer = {
    uiPackage = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      description = "Built admin-ui/app bundle served by the installer browser watcher.";
    };
    watchPort = lib.mkOption {
      type = lib.types.port;
      default = 80;
      description = "TCP port for the installer's read-only browser progress watcher.";
    };
  };

  config = lib.mkIf cfg.autorun {
    networking.firewall.allowedTCPPorts = [ cfg.watchPort ];

    losos.mdns.enable = lib.mkDefault true;
    losos.mdns.services.losos-installer = ''
      Name=%H
      Type=_http._tcp
      Port=${toString cfg.watchPort}
      TxtText=path=/install/
    '';

    systemd.services.losos-installer.path = [ pkgs.iproute2 ];
    systemd.services.losos-installer.environment =
      {
        LOSOS_INSTALL_WATCH_PORT = toString cfg.watchPort;
      }
      // lib.optionalAttrs (cfg.uiPackage != null) {
        LOSOS_INSTALL_UI_DIR = "${cfg.uiPackage}";
      };
  };
}
