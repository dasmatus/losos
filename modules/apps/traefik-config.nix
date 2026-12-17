# Traefik's static configuration and the LAN-only middleware: one
# entrypoint per port of losos.apps.ports, the Docker provider on
# notshared's Podman API, the file provider on traefikDir.
{
  pkgs,
  lib,
  common,
}:

let
  inherit (common) cfg podmanApiSocket traefikDir;
  yaml = pkgs.formats.yaml { };
  # The same guard as lan-only.nix, in Traefik's terms: the RFC 1918 ranges
  # with the mesh's pod network (10.42.0.0/16) cut out, because
  # ipAllowList has no deny. Loopback matches none of them, so the tunnel
  # (which delivers from 127.0.0.1) is turned away as on the admin routes.
  # lan-only.nix's other line, a source equal to the address it arrived
  # on, guards routes nothing else on the box can reach; an app's port is
  # on 127.0.0.1 for anything on the box anyway, so it adds nothing here.
  lanRanges = [
    "10.0.0.0/11"
    "10.32.0.0/13"
    "10.40.0.0/15"
    "10.43.0.0/16"
    "10.44.0.0/14"
    "10.48.0.0/12"
    "10.64.0.0/10"
    "10.128.0.0/9"
    "172.16.0.0/12"
    "192.168.0.0/16"
  ];
  ipv6Refuse = "INPUT -p tcp --dport ${toString cfg.ports.from}:${toString cfg.ports.to} -j REJECT --reject-with tcp-reset";
  traefikMiddleware = yaml.generate "losos-traefik-middleware.yml" {
    http.middlewares.lan-only.ipAllowList.sourceRange = lanRanges;
  };

  # One entrypoint per port of the range, on every address. No read timeout:
  # an upload to an app is as long as it is, and Traefik's default cuts a
  # request at 60 s.
  traefikStatic = yaml.generate "losos-traefik.yml" {
    global = {
      checkNewVersion = false;
      sendAnonymousUsage = false;
    };
    log.level = "WARN";
    entryPoints = {
      # `api.insecure` serves the API on the entrypoint of this name.
      traefik.address = "127.0.0.1:${toString cfg.traefikPort}";
    }
    // lib.listToAttrs (
      map (
        port:
        lib.nameValuePair "port-${toString port}" {
          address = ":${toString port}";
          transport.respondingTimeouts = {
            readTimeout = "0s";
            writeTimeout = "0s";
            idleTimeout = "1h";
          };
        }
      ) (lib.range cfg.ports.from cfg.ports.to)
    );
    providers = {
      docker = {
        endpoint = "unix://${podmanApiSocket}";
        exposedByDefault = false;
        watch = true;
      };
      file = {
        directory = traefikDir;
        watch = true;
      };
    };
    api = {
      insecure = true;
      dashboard = false;
    };
    ping.entryPoint = "traefik";
    metrics.prometheus = {
      entryPoint = "traefik";
      addEntryPointsLabels = true;
      addRoutersLabels = true;
      addServicesLabels = true;
      buckets = [
        0.05
        0.1
        0.25
        0.5
        1.0
        2.5
        5.0
      ];
    };
  };
in
{
  inherit ipv6Refuse;
  middleware = traefikMiddleware;
  static = traefikStatic;
}
