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

  # The box's own cluster (modules/cluster.nix). Apps no longer run in it;
  # an app installed there as a chart before can still be taken away.
  localCluster = config.services.k3s.enable;
  kubeconfig = "/etc/rancher/k3s/k3s.yaml";
  # Installs from the Apps pane.
  enabled = cfg.enable && pkg != null;
  # Anything at all on Podman: installs, or the box's own apps.
  podmanOn = pkg != null && (cfg.enable || cfg.builtin != { });
  builtinNames = lib.attrNames cfg.builtin;

  # The three accounts apps run as, each with its own sub-id base:
  # `notshared` the owner's, `shared` the mesh's (Mesh CI's runner shares
  # the range, modules/ci.nix), `kindashared` the local gateways'.
  appUsers = [
    "notshared"
    "shared"
    "kindashared"
  ];
  subIdBase = {
    notshared = 200000;
    shared = 300000;
    kindashared = 400000;
  };

  owner = config.users.users.notshared;
  podmanRoot = "/var/lib/losos-podman";
  podmanHome = "${podmanRoot}/notshared";
  appsRepo = "${podmanHome}/apps";
  runtimeDir = "/run/user/${toString owner.uid}";
  podmanPkg = config.virtualisation.podman.package;
  stateDir = "/var/lib/losos/apps";
  # Root's copy of each shaped project's compose.json and images.txt
  # (compose::held_dir), what the generated units are made from.
  heldDir = "${podmanRoot}/held";
  # The system manager's quadlet search path, one folder per app.
  quadletDir = "/etc/containers/systemd/losos-apps";
  # Traefik's file provider: the LAN-only middleware and a route file per
  # app whose containers Traefik cannot see (any account but notshared).
  traefikDir = "/var/lib/losos-apps/traefik";
  traefikApi = "http://127.0.0.1:${toString cfg.traefikPort}";
  podmanApiSocket = "/run/losos-podman-api/podman.sock";

  # notshared's Podman environment, for the API Traefik reads.
  podmanEnv = {
    XDG_RUNTIME_DIR = runtimeDir;
    DBUS_SESSION_BUS_ADDRESS = "unix:path=${runtimeDir}/bus";
    CONTAINERS_STORAGE_CONF = "${appUserStorage "notshared"}";
  };

  appUserUid = u: toString config.users.users.${u}.uid;
  # Each account's own image store under /var (persisted).
  appUserStorage =
    u:
    pkgs.writeText "losos-quadlets-app-${u}-storage.conf" ''
      [storage]
      driver = "overlay"
      graphroot = "${podmanRoot}/${u}/storage"
      runroot = "/run/user/${appUserUid u}/containers"
    '';

  # The [Service] lines appended to every generated .container file:
  # Podman rootless as the app's account, its runtime directory (linger's
  # user manager makes it), its store, and the setuid wrappers on PATH.
  quadletService =
    u:
    pkgs.writeText "losos-app-quadlet-${u}-service.conf" ''
      [Service]
      User=${u}
      Group=${u}
      Environment="XDG_RUNTIME_DIR=/run/user/${appUserUid u}"
      Environment="CONTAINERS_STORAGE_CONF=${appUserStorage u}"
      Environment="PATH=/run/wrappers/bin:${podmanPkg}/bin"
      Restart=on-failure
      RestartSec=5s
    '';

  # A bash `case` that sets `$1` from the app's account, one arm each.
  caseByUser = var: f: ''
    case "${"$"}${var}" in
      ${lib.concatMapStringsSep "\n    " (u: "${u}) ${f u} ;;") appUsers}
    esac
  '';

  # Ports an app may not listen on: everything the box listens on or may,
  # and the forward range, which Traefik holds. An app on one of these
  # would fail to bind, or after a reboot take the port from its owner.
  reserved = lib.unique (
    [
      80
      443
      config.losos.admin.apiPort
      3000 # LosOS Repos, modules/repos.nix
      config.losos.lab.libvirt.port
      5432
      6379
      6443
      6444
      9345
      10010
      10248
      10249
      10250
      10256
      10257
      10258
      10259
      config.losos.cluster.kubeletPort
      10268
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
