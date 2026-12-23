# What every part of the apps module reads: the switches, the three
# accounts apps run as, where their files are, and the ports an app may
# not take. A plain function, imported by the other files of this folder.
{
  pkgs,
  lib,
  config,
}:

rec {
  cfg = config.losos.apps;
  pkg = config.losos.backend.package;

  # Installs from the Apps pane.
  enabled = cfg.enable && pkg != null;
  # Anything at all to run: installs, or the box's own apps.
  appsOn = pkg != null && (cfg.enable || cfg.builtin != { });
  builtinNames = lib.attrNames cfg.builtin;

  # The three accounts apps run as, each on its own Docker
  # (modules/docker.nix): `notshared` the owner's, `shared` the mesh's,
  # `kindashared` the local gateways'.
  appUsers = [
    "notshared"
    "shared"
    "kindashared"
  ];

  # The owner's Git repository of installed apps. It keeps the address it
  # had when apps ran on Podman, and with it its history.
  repoHome = "/var/lib/losos-podman/notshared";
  appsRepo = "${repoHome}/apps";
  stateDir = "/var/lib/losos/apps";
  deploy = config.lososInternal.stacks.deploy;
  # Traefik's file provider: the LAN-only middleware and a route file per
  # app and store service.
  traefikDir = "/var/lib/losos-apps/traefik";
  traefikApi = "http://127.0.0.1:${toString cfg.traefikPort}";

  # Ports an app may not listen on: everything the box listens on or may,
  # and the forward range, which Traefik holds. An app on one of these
  # would fail to bind, or after a reboot take the port from its owner. The
  # Swarm ports are the mesh's and the accounts' own (modules/stacks/).
  reserved = lib.unique (
    [
      80
      443
      config.losos.admin.apiPort
      3000 # LosOS Repos, modules/repos.nix
      2377
      2471
      2472
      2473
      5432
      6379
      7946
      cfg.traefikPort
    ]
    ++ lib.range cfg.ports.from cfg.ports.to
  );
  reservedArg = lib.concatMapStringsSep "," toString reserved;

  # The box's own apps: the port each page listens on, and where its
  # Compose file and files are in the store.
  builtinPort = b: b.compose."x-losos".port or null;
  builtinTaken = lib.mapAttrsToList (n: b: "${toString (builtinPort b)}=${n}") (
    lib.filterAttrs (_: b: builtinPort b != null) cfg.builtin
  );
  builtinSource =
    name: b:
    pkgs.runCommand "losos-app-${name}" { } ''
      mkdir -p $out/files
      cp ${pkgs.writeText "compose.json" (builtins.toJSON b.compose)} $out/compose.json
      ${lib.optionalString (b.files != null) "cp -r ${b.files}/. $out/files/"}
    '';
}
