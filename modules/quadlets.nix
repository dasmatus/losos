# The box's own services as Podman quadlets.
#
# Two services move into containers here, run by systemd through quadlet
# (a `.container` file in /etc/containers/systemd that the quadlet generator
# turns into a unit of its own):
#
#   authelia-<name>   every enabled Authelia instance — on the appliance,
#                     LosOS Login (modules/identity.nix), the box's own
#                     Authelia. Same binary, same rendered configuration,
#                     same socket, same secrets — the process runs in a
#                     Podman container on the host network instead of
#                     straight on the host, so nginx (auth_request), lososd
#                     (LOSOS_LOGIN_ADDR) and the file watcher notice no
#                     difference.
#   losos-webui       the admin pages' SPA (losos.admin.ui). nginx keeps the
#                     front door and its guards (the LAN rule, the
#                     sub_filter for the no-JavaScript sign-in, the
#                     server-level headers); the document root and the SPA
#                     fallback move into a small nginx container on
#                     loopback, which the front vhost proxies to.
#
# ROOTLESS, AS ONE OF THE BOX'S OWN ACCOUNTS. The containers run under the
# side account (lososInternal.quadlets.user): `notshared`, the owner's
# account, by default — `shared` or `kindashared` on a box that lends
# itself to a mesh or to its local gateways, the same three accounts
# lososInternal.sideUser picks between. Each account has its own sub-id
# range and its own Podman store, so the variants never share an image or
# a container; keep-id maps the account's own uid into the namespace, and
# every unit runs as the account (its runtime directory from linger's user
# manager, the wrappers on PATH). What the container must read, the
# modules that own it make readable by that account: the identity module's
# people file and session redis follow the account (their group is the
# account's, in quadlet mode), the secrets ride the unit's own
# LoadCredential lines, and the state directories are the account's
# (losos-quadlet-prepare makes them so).
#
# DAEMONLESS, as Podman is: no `podman system service` and no session bus
# — every unit runs `podman run` itself, conmon is one process per
# container, and the unit is the cgroup.
#
# WHY QUADLETS. A quadlet unit is a unit of its own: `systemd-analyze
# critical-chain`, the journal, `systemctl show` and a restart speak of one
# container each, where a `podman-compose up` or a big service hides several
# behind one unit with timing of the whole. Startup timing per service is
# then a matter of reading InactiveExit and ActiveEnter off the unit (the
# nix/tests/quadlets.nix test does exactly that), and updating one of them
# is loading a new image and restarting its unit, without touching the
# others or the NixOS generation beneath.
#
# WHAT IS DERIVED, NOT ASSUMED. Every generated unit keeps the name the
# NixOS Authelia module gives the native one (the option's `name`, which
# defaults to the instance's attribute), the user and group are the
# module's own, and the port, the socket, the people file, the storage, the
# notifier and the portal assets all come out of the instance's `settings`,
# as do the secret files and the `..._FILE` variables — nothing here
# repeats a value the configuration already states. The unit ordering
# identity.nix gives the native unit arrives through the `autheliaUnit`
# option below, so it is written in one place.
#
# What stays on the host: nginx itself (the front door holds sockets and
# guards no container should own), redis (Authelia's session store, a
# socket only its group may open, mounted into the container), and the
# credential machinery of modules/credentials.nix: the generated unit keeps
# the native unit's name, so the store's LoadCredential lines and every
# `systemctl try-restart <unit>` elsewhere in this tree keep working
# unchanged.
#
# The conversion is opt-in (lososInternal.quadlets.enable): the appliance
# defaults to the native services until the VM test has held a boot of this.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:

let
  cfg = config.lososInternal.quadlets;
  yaml = pkgs.formats.yaml { };

  # The credential directory systemd opens for a generated unit's
  # LoadCredential lines. The native unit's `%d` expands to the same
  # place, so the `..._FILE=%d/...` variables work verbatim once `%d` is
  # written out.
  credDirOf = unit: "/run/credentials/${unit}.service";

  # One enabled Authelia instance, as the conversion runs it: the unit
  # name is the module's own rule (`authelia`, `-<name>` when the instance
  # has a name, which defaults to the instance's attribute), the user and
  # group the module made, the rendered configuration and the paths out of
  # its settings. An instance that configures nothing the container needs
  # to see simply contributes fewer mounts.
  instancesOf =
    { instance, ... }:
    let
      # The module names the unit after `name`, which defaults to the
      # instance's attribute; the empty name is the bare `authelia`.
      inherit (instance) name;
      unit = "authelia" + lib.optionalString (name != "") "-${name}";
      credDir = credDirOf unit;
      configFile = yaml.generate "${unit}-config.yml" instance.settings;
      configFiles = [ configFile ] ++ instance.settingsFiles;

      # The Authelia module's secret options, with the `..._FILE` variable
      # each one becomes: what the native unit's environment and
      # LoadCredential lines are, the generated unit's are too.
      secretOpts = {
        jwtSecretFile = "AUTHELIA_IDENTITY_VALIDATION_RESET_PASSWORD_JWT_SECRET_FILE";
        storageEncryptionKeyFile = "AUTHELIA_STORAGE_ENCRYPTION_KEY_FILE";
        sessionSecretFile = "AUTHELIA_SESSION_SECRET_FILE";
        oidcHmacSecretFile = "AUTHELIA_IDENTITY_PROVIDERS_OIDC_HMAC_SECRET_FILE";
      };
      setSecretOpts = lib.filter (opt: instance.secrets.${opt} != null) (lib.attrNames secretOpts);

      # The `..._FILE` variables name `%d/...` on the native unit; the
      # container knows the directory by its full name. The module's own
      # secret options (`secrets.*_FILE`) become variables the same way it
      # makes them variables of the native unit, by option name — the name
      # the file carries in the credential directory.
      env = lib.mapAttrs (_: v: lib.replaceStrings [ "%d" ] [ credDir ] v) (
        instance.environmentVariables
        // (lib.listToAttrs (map (opt: lib.nameValuePair secretOpts.${opt} "%d/${opt}") setSecretOpts))
      );

      # The same secrets as the LoadCredential lines the module puts on
      # the native unit — plus whatever the module that configured the
      # instance (the identity module) hands over through the option
      # below.
      loadCredentials =
        cfg.autheliaUnit.loadCredentials ++ map (opt: "${opt}:${instance.secrets.${opt}}") setSecretOpts;

      # Paths from the settings the container must see at the same path.
      # Directories of files it reads go in read-only, its own storage and
      # the notification file read-write, the redis socket and the
      # credential directory as they are. Nothing here mounts a path that
      # does not exist at the time the unit starts: the unit orders itself
      # after what makes them (the `autheliaUnit` option's ordering
      # below).
      dirOfPath = p: lib.optionalString (p != null && lib.hasPrefix "/" p) (lib.dirOf p);
      maybeVolume = p: mode: lib.optionalString (p != null) "${p}:${p}${mode}";
      volumes =
        let
          s = instance.settings;
          redis = s.session.redis.host or null;
        in
        lib.unique (
          lib.filter (v: v != "") [
            (maybeVolume (s.server.asset_path or null) ":ro")
            (maybeVolume (dirOfPath (s.authentication_backend.file.path or null)) ":ro")
            (maybeVolume (dirOfPath (s.storage.local.path or null)) "")
            (maybeVolume (dirOfPath (s.notifier.filesystem.filename or null)) "")
            (lib.optionalString (
              redis != null && lib.hasPrefix "/" redis
            ) "${dirOfPath redis}:${dirOfPath redis}")
            (maybeVolume credDir ":ro")
            # The rendered configuration: the generated YAML, then every
            # settingsFile beside it (the session domains, the OIDC
            # signing key's template).
            (lib.concatStringsSep "\n" (map (f: "${f}:${f}:ro") configFiles))
          ]
        );

      imageRef = "localhost/${unit}:local";
      # The instance's image: the package as the native unit ran it, theme
      # and all, as a container image the loader puts in Podman's store.
      image = pkgs.dockerTools.buildLayeredImage {
        name = "localhost/${unit}";
        tag = "local";
        contents = [ instance.package ];
        config.Entrypoint = [ "/bin/authelia" ];
      };
      # What the container writes (its storage, its notifier file): the
      # directories the prepare unit makes the side account's own, since
      # the container runs as that account and the native unit's
      # StateDirectory (Authelia's own user) does not exist here.
      rwDirs = lib.unique (
        lib.filter (p: p != "" && p != null) [
          (dirOfPath (instance.settings.storage.local.path or null))
          (dirOfPath (instance.settings.notifier.filesystem.filename or null))
        ]
      );
      stateDirs = lib.concatStringsSep " " rwDirs;
    in
    {
      inherit
        instance
        unit
        credDir
        env
        loadCredentials
        volumes
        configFile
        configFiles
        imageRef
        image
        stateDirs
        ;
      container = pkgs.writeText "${unit}.container" ''
        # Generated by modules/quadlets.nix: ${unit}, in a container — the
        # native unit's process, the same configuration, on the host
        # network. Rootless Podman as ${cfg.user}: keep-id maps the
        # account's own uid into the namespace, so the process runs as
        # ${cfg.user} (uid ${toString sideUid}) on the host and in the
        # container alike, and the unit runs as the account.
        [Container]
        Image=${imageRef}
        ContainerName=${unit}
        Network=host
        UserNS=keep-id
        User=${toString sideUid}
        NoNewPrivileges=true
        ${lib.concatMapStringsSep "\n" (v: "Volume=${v}") volumes}
        ${lib.concatMapStringsSep "\n" (k: "Environment=${k}=${env.${k}}") (lib.attrNames env)}
        Environment=CREDENTIALS_DIRECTORY=${credDir}
        Exec=--config=${lib.concatStringsSep "," configFiles}

        [Unit]
        Description=Authelia (${unit}), in a Podman container
        After=losos-quadlet-prepare.service user@${toString sideUid}.service ${lib.concatStringsSep " " cfg.autheliaUnit.after}
        Requires=losos-quadlet-prepare.service ${lib.concatStringsSep " " cfg.autheliaUnit.requires}
        ${lib.optionalString (
          cfg.autheliaUnit.wants != [ ]
        ) "Wants=${lib.concatStringsSep " " cfg.autheliaUnit.wants}"}
        ${lib.optionalString (
          cfg.autheliaUnit.conditionPathExists != null
        ) "ConditionPathExists=${cfg.autheliaUnit.conditionPathExists}"}

        [Service]
        # The account the container runs as, rootless: the store, the
        # runtime directory and the wrappers on PATH.
        User=${cfg.user}
        Group=${cfg.user}
        ${serviceEnv}
        # The same keep-alive the native unit had.
        Restart=always
        RestartSec=5s
        # The secrets, through the same credential machinery as before: the
        # generated unit keeps the native name, so the credential store's
        # entries for it apply as they always did.
        ${lib.concatMapStringsSep "\n" (c: "LoadCredential=${c}") loadCredentials}
        ${lib.concatMapStringsSep "\n" (k: "Environment=${k}=${env.${k}}") (lib.attrNames env)}
        Environment=CREDENTIALS_DIRECTORY=${credDir}
        # Read the configuration on the host before the container runs: a
        # broken configuration fails the start, as the native unit's
        # ExecStartPre did.
        ExecStartPre=${instance.package}/bin/authelia --config=${lib.concatStringsSep "," configFiles} validate-config

        [Install]
        WantedBy=multi-user.target
      '';
    };

  autheliaInstances = map instancesOf (
    lib.filter (pair: pair.instance.enable) (
      lib.mapAttrsToList (key: instance: { inherit key instance; }) config.services.authelia.instances
    )
  );

  # The web UI's image: nginx (for the SPA fallback, which darkhttpd has
  # no idea of) and the bundle copied into the image, so the container
  # serves what the front vhost's document root served, deep links
  # included.
  webuiRoot = pkgs.runCommand "losos-webui-root" { } ''
    mkdir -p $out/srv
    cp -r ${config.losos.admin.ui}/. $out/srv/
  '';
  webuiConf = pkgs.writeText "losos-webui-nginx.conf" ''
    pid /run/nginx.pid;
    error_log /dev/stderr warn;
    events { }
    http {
      access_log /dev/stdout;
      include ${pkgs.nginx}/conf/mime.types;
      server {
        listen 127.0.0.1:${toString cfg.uiPort};
        root ${webuiRoot}/srv;
        index index.html;
        location / {
          try_files $uri $uri/ /index.html;
        }
      }
    }
  '';
  webuiImageRef = "localhost/losos-webui:local";
  webuiImage = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-webui";
    tag = "local";
    contents = [
      pkgs.nginx
      webuiRoot
    ];
    # daemon off: the container's main process is nginx itself, and the
    # unit's restart is systemd's. The configuration arrives as a mount —
    # the same way Authelia's does — so the file is not a layer of its
    # own.
    config.Cmd = [
      "/bin/nginx"
      "-c"
      "${webuiConf}"
      "-g"
      "daemon off;"
    ];
  };
  webuiContainer = pkgs.writeText "losos-webui.container" ''
    # Generated by modules/quadlets.nix. The admin pages' SPA, in a
    # container; nginx proxies the front vhost's document root to it.
    # Rootless Podman as ${cfg.user}, keep-id: the process runs as the
    # account's own uid.
    [Container]
    Image=${webuiImageRef}
    ContainerName=losos-webui
    Network=host
    UserNS=keep-id
    User=${toString sideUid}
    NoNewPrivileges=true
    Volume=${webuiConf}:${webuiConf}:ro

    [Unit]
    Description=The admin pages' web UI, in a Podman container
    After=losos-quadlet-prepare.service user@${toString sideUid}.service
    Requires=losos-quadlet-prepare.service

    [Service]
    # Rootless, as the account: its runtime directory and store, the
    # wrappers and the podman wrapper on PATH.
    User=${cfg.user}
    Group=${cfg.user}
    ${serviceEnv}
    Restart=always
    RestartSec=5s

    [Install]
    WantedBy=multi-user.target
  '';

  uiConverted = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;

  # The account the containers run as (lososInternal.quadlets.user): the
  # same three accounts the box's own side model has, each with its own
  # sub-id range (never overlapping another's), its own Podman store under
  # /var and its own user manager — linger from boot, because rootless
  # Podman wants one and the box has no login to start it. `notshared`'s
  # range is the apps module's own (modules/apps.nix), so a converted
  # service and an app of the same account share one range, as one store.
  podmanPkg = config.virtualisation.podman.package;
  sideUser = config.users.users.${cfg.user};
  sideUid = sideUser.uid;
  runtimeDir = "/run/user/${toString sideUid}";
  podmanRoot = "/var/lib/losos-podman";
  podmanHome = "${podmanRoot}/${cfg.user}";
  subIdBase = {
    notshared = 200000;
    shared = 300000;
    kindashared = 400000;
  };
  storageConf = pkgs.writeText "losos-quadlets-${cfg.user}-storage.conf" ''
    [storage]
    driver = "overlay"
    graphroot = "${podmanHome}/storage"
    runroot = "${runtimeDir}/containers"
  '';

  # The environment of a unit that runs Podman rootless as the side user,
  # as .container [Service] lines: the account's runtime directory
  # (linger's user manager makes it), the account's own store, and the
  # setuid wrappers (newuidmap, newgidmap) plus the podman wrapper on
  # PATH.
  #
  # Daemonless by design, as Podman is: no `podman system service` and no
  # session bus — each unit runs `podman run` itself, conmon is one
  # process per container, and the unit is the cgroup. (The tree's one
  # long-running API, losos-podman-api for Traefik, is socket-activated
  # and predates this module.)
  serviceEnvMap = {
    XDG_RUNTIME_DIR = runtimeDir;
    CONTAINERS_STORAGE_CONF = "${storageConf}";
    PATH = "/run/wrappers/bin:${podmanPkg}/bin";
  };
  serviceEnv = lib.concatStringsSep "\n" (
    map (k: "Environment=\"${k}=${serviceEnvMap.${k}}\"") (lib.attrNames serviceEnvMap)
  );

  # Images load into the account's own store once, by marker under /var
  # (which /persist keeps): a boot after an update loads only what
  # changed.
  images =
    map (i: {
      inherit (i) imageRef;
      archive = i.image;
    }) autheliaInstances
    ++ lib.optionals uiConverted [
      {
        imageRef = webuiImageRef;
        archive = webuiImage;
      }
    ];
  # ── The app store ───────────────────────────────────────────────────────
  # lososd writes `store.json` and one `installed/<id>.json` per install.
  # This unit (a systemd path unit watches the directory too) turns each
  # MCP and each Docker Hub service into its OWN rootless .container file,
  # using the same jq generator and the same rootless [Service] stub the
  # installed apps use. Every field of a record is revalidated by the sync
  # script: a record is data, never a unit directive.
  storeCfg = config.losos.store;
  storeUid = config.users.users.notshared.uid;
  storeSync = pkgs.writeShellScriptBin "losos-store-sync" ''
    # losos-store-sync, inline here so every external command is an absolute
    # store path (no assembled PATH) and this box's paths and limits are
    # interpolated straight into the script. Nothing is derived from the
    # network.
    #
    # The records under the store state dir are DATA, not code. Every field that
    # reaches a unit is revalidated here; a record an unprivileged account could
    # edit is refused outright, and this root-run unit is the only writer of the
    # credentials directory.

    set -euo pipefail

    state="''${LOSOS_STORE_DIR:-${storeCfg.stateDir}}"
    qdir="''${LOSOS_STORE_QUADLET_DIR:-${storeCfg.quadletDir}}"
    dry="''${LOSOS_STORE_DRY_RUN:-0}"
    trustUid="''${LOSOS_STORE_TRUST_UID:-0}"
    uid="${toString storeUid}"
    user="notshared"
    group="notshared"
    dataDir="''${LOSOS_STORE_DATA_DIR:-${storeCfg.dataDir}}"
    # A stdio MCP's socket lives under /run/losos-store/<id>, not the
    # account's /run/user: lososd, which calls the tools, runs with
    # ProtectHome=true, and that hides every /run/user directory from it.
    socketRoot="''${LOSOS_STORE_SOCKET_DIR:-/run/losos-store}"
    registries="${lib.concatStringsSep " " storeCfg.allowedRegistries}"
    mcpFrom="${toString storeCfg.mcpPorts.from}"
    mcpTo="${toString storeCfg.mcpPorts.to}"
    appsFrom="${toString config.losos.apps.ports.from}"
    appsTo="${toString config.losos.apps.ports.to}"
    socat="${pkgs.socat}/bin/socat"
    traefikDir="''${LOSOS_STORE_TRAEFIK_DIR:-${config.lososInternal.apps.traefikDir}}"

    tmp=$( ${pkgs.coreutils}/bin/mktemp -d)
    trap '${pkgs.coreutils}/bin/rm -rf "$tmp"' EXIT
    log() { printf 'losos-store-sync: %s\n' "$*" >&2; }

    # A record is trusted only while root owns it and neither its group nor
    # anybody else can write it. This is the line an unprivileged install cannot
    # cross: a file in a world-writable directory never becomes a root-started
    # unit, whatever it says.
    trusted() {
      local path="$1" owner mode
      if [[ ! -e "$path" || -L "$path" ]]; then
        log "refusing $path: missing or a symlink"
        return 1
      fi
      owner=$( ${pkgs.coreutils}/bin/stat -c %u "$path")
      mode=$( ${pkgs.coreutils}/bin/stat -c %a "$path")
      if [[ "$owner" != "$trustUid" ]]; then
        log "refusing $path: owned by uid $owner, not uid $trustUid"
        return 1
      fi
      if (( (8#$mode & 022) != 0 )); then
        log "refusing $path: mode $mode is group/other writable"
        return 1
      fi
    }

    ${pkgs.coreutils}/bin/mkdir -p "$qdir" "$state/credentials" "$state/mcp" "$state/services" "$state/launchers"
    registriesJson=$( ${pkgs.jq}/bin/jq -nc --arg r "$registries" '$r | split(" ") | map(select(. != ""))')

    # The ids come from every shape lososd may write: `store.json` with an
    # `installed` array, the registry's `installed.json` with `items`, and one
    # file per install under `installed/`. The per-install file is always the
    # source of the record's contents.
    ids=""
    if [[ -e "$state/store.json" ]]; then
      trusted "$state" || exit 0
      trusted "$state/installed" || exit 0
      trusted "$state/store.json" || exit 0
      ids=$( ${pkgs.jq}/bin/jq -r '(.installed // []) | .[] | (.id // .) | tostring' "$state/store.json" 2>/dev/null) || {
        log "store.json is not valid JSON; nothing is generated"
        exit 0
      }
    fi
    if [[ -e "$state/installed.json" ]] && trusted "$state/installed.json"; then
      ids="$ids
    $( ${pkgs.jq}/bin/jq -r '((.items // .) | .[]) | (.id // .itemId // .) | tostring' "$state/installed.json" 2>/dev/null || ${pkgs.coreutils}/bin/true)"
    fi
    if [[ -d "$state/installed" ]]; then
      ids="$ids
    $( ${pkgs.findutils}/bin/find "$state/installed" -maxdepth 1 -type f -name '*.json' -printf '%f\n' | ${pkgs.gnused}/bin/sed 's/\.json$//')"
    fi
    ids=$(printf '%s\n' "$ids" | ${pkgs.gnused}/bin/sed '/^$/d' | ${pkgs.coreutils}/bin/sort -u)

    expected=()
    for id in $ids; do
      # Never use a record name as a path or a unit name before it is clean.
      [[ "$id" =~ ^[a-z0-9][a-z0-9_-]{0,47}$ ]] || {
        log "refusing id $id: not a store id"
        continue
      }
      record="$state/installed/$id.json"
      trusted "$record" || continue

      # One jq program decides whether the record may run at all. It returns a
      # normalised object; everything else in the record is discarded. In
      # particular none of the fields that could ask for root, a capability, a
      # device, a host path or a cluster token is copied into the output.
      if ! ${pkgs.jq}/bin/jq -e --arg id "$id" --argjson registries "$registriesJson" \
        --argjson mcpFrom "$mcpFrom" --argjson mcpTo "$mcpTo" \
        --argjson appsFrom "$appsFrom" --argjson appsTo "$appsTo" \
        --arg npm "${storeCfg.mcpRuntimes.npm}" --arg pip "${storeCfg.mcpRuntimes.pip}" --arg cargo "${storeCfg.mcpRuntimes.cargo}" '
        def refok:
          split("/") as $parts | $parts[0] as $host
          | (test("^[a-z0-9][a-z0-9._/-]{0,200}(:[A-Za-z0-9._-]{1,64})?(@sha256:[0-9a-f]{64})?$")
             and (contains("//") | not) and (contains("..") | not)
             and (if (($parts | length) > 1) and ($host | test("[.:]"))
                  then ($registries | index($host)) != null else true end));
        def npmeok: test("^(@[a-z0-9][a-z0-9._-]*/)?[a-z0-9][a-z0-9._-]*(@[A-Za-z0-9._+-]+)?$");
        def pipeok: test("^[A-Za-z0-9][A-Za-z0-9._-]*(==[A-Za-z0-9._+!-]+)?$");
        def cargook: test("^[a-z0-9][a-z0-9_-]{0,63}(@[A-Za-z0-9._+-]+)?$");
        (if type == "object"
         then . + { source: (.runtime // .source), installRef: (.package // .installRef) }
         else . end) as $r
        | $r
        | if ($r | type) != "object" then error("not an object") else . end
        | if ($r.id | type) != "string" or ($r.id | test("^[a-z0-9][a-z0-9_-]{0,47}$") | not) or $r.id != $id
          then error("bad id") else . end
        | if any($r | keys[]; test("^(privileged|cap_add|capAdd|cap_drop|devices|device|pid|ipc|network_mode|networkMode|volumes|volume|binds|tmpfs|user|runAs|uid|gid|userns|userns_mode|security_opt|securityOpt|cgroup|restart_policy|secrets|env_file|podman_args|PodmanArgs|entrypoint)$"))
          then error("the record asks for a privilege or a mount of its own") else . end
        | if ($r.kind | IN("mcp", "service") | not) then error("bad kind") else . end
        | if ($r.name | type) != "string" or ($r.name | length) == 0 or ($r.name | length) > 80
             or ($r.name | explode | any(. < 32 or . == 127 or . == 34 or . == 92))
          then error("bad name") else . end
        | if ($r.target | IN("assistant", "box") | not) then error("bad target") else . end
        | if ($r.source | IN("npm", "pip", "cargo", "oci", "dockerhub") | not) then error("bad source") else . end
        | if ($r.kind == "mcp" and ($r.source | IN("npm", "pip", "cargo", "oci") | not))
          or ($r.kind == "service" and ($r.source | IN("dockerhub", "oci") | not))
          then error("source does not match kind") else . end
        | if ($r.installRef | type) != "string" then error("bad installRef") else . end
        | if (($r.source == "oci" or $r.source == "dockerhub") and ($r.installRef | refok | not))
          then error("installRef is not an allowlisted OCI ref") else . end
        | if ($r.source == "npm" and ($r.installRef | npmeok | not))
          then error("installRef is not an npm package") else . end
        | if ($r.source == "pip" and ($r.installRef | pipeok | not))
          then error("installRef is not a pip package") else . end
        | if ($r.source == "cargo" and ($r.installRef | cargook | not))
          then error("installRef is not a cargo crate") else . end
        | if ($r.assistantSlug != null and (
              ($r.assistantSlug | type) != "string"
              or ($r.assistantSlug | test("^[a-z0-9][a-z0-9-]{0,39}$") | not)))
          then error("bad assistantSlug") else . end
        | ($r.values // {}) as $v
        | if ($v | type) != "object" then error("values must be an object") else . end
        | if any($v | keys[];
                 (test("^[A-Za-z_][A-Za-z0-9_]*$") | not)
                 or test("(KUBECONFIG|KUBE_|CREDENTIAL|SERVICE_ACCOUNT|SA_TOKEN|RANCHER|DOCKER_CONFIG|SSH_AUTH|GPG_)"))
          then error("a value names a cluster credential or is not an env name") else . end
        | if any($v | to_entries[] | select(.key | IN("transport", "command", "port", "frontPort") | not);
                 (.value | type | IN("string", "number", "boolean") | not)
                 or ((.value | tostring | length) > 4096)
                 or (.value | tostring | test("\\n|\\r|\\t"))
                 or (.value | tostring | contains("\""))
                 or (.value | tostring | contains("\\")))
          then error("values must be short single-line scalars") else . end
        | ($v.transport // $r.transport // (if $v.port then "http" else "stdio" end)) as $transport
        | if ($transport | IN("stdio", "http") | not) then error("bad transport") else . end
        | if ($v.port != null and ($v.port | type) != "number")
          or ($v.frontPort != null and ($v.frontPort | type) != "number")
          then error("ports must be numbers") else . end
        | if ($r.kind == "mcp" and $transport == "http" and $v.port != null
               and ($v.port < $mcpFrom or $v.port > $mcpTo))
          then error("MCP port is outside losos.store.mcpPorts") else . end
        | if ($r.kind == "service" and $v.frontPort != null
               and ($v.frontPort < $appsFrom or $v.frontPort > $appsTo))
          then error("service port is outside losos.apps.ports") else . end
        | ($v.command // $r.command // []) as $cmd
        | if ($cmd | type) != "array"
          or any($cmd[]; (type != "string") or (test("^[A-Za-z0-9_./@:=%+,-]{1,256}$") | not))
          then error("command must be simple shell words") else . end
        | if any($cmd[]; test("(?i)(token=|password=|passwd=|secret=|api_key=|apikey=|--token|--password|--api-key|bearer_|private_key=)"))
          then error("a command carries a secret; put it in values, which is loaded as a credential") else . end
        | {
            id: $r.id,
            kind: $r.kind,
            name: ($r.name | .[0:64]),
            source: $r.source,
            installRef: $r.installRef,
            target: $r.target,
            assistantSlug: $r.assistantSlug,
            transport: $transport,
            command: $cmd,
            port: $v.port,
            frontPort: $v.frontPort,
            image: (if $r.source == "npm" then $npm
                    elif $r.source == "pip" then $pip
                    elif $r.source == "cargo" then $cargo
                    else $r.installRef end),
            env: ($v | del(.transport, .command, .port, .frontPort)),
          }
      ' "$record" > "$tmp/$id.json" 2> "$tmp/$id.err"; then
        log "refusing $id: $( ${pkgs.coreutils}/bin/tail -n 1 "$tmp/$id.err")"
        continue
      fi

      kind=$( ${pkgs.jq}/bin/jq -r .kind "$tmp/$id.json")
      unit="losos-store-$kind-$id"
      expected+=("$unit.container")
      envDir="$state/credentials/$id"
      envFile="$envDir/env"
      launcherDir="$state/launchers/$id"
      manifestDir="$state/mcp"
      [[ "$kind" == "service" ]] && manifestDir="$state/services"
      ${pkgs.coreutils}/bin/mkdir -p "$envDir" "$launcherDir" "$manifestDir"
      ${pkgs.coreutils}/bin/chmod 0700 "$envDir"

      # Secrets go here, never into a unit file. systemd's LoadCredential puts
      # this file in the unit's own credential directory, and Podman reads it as
      # an env file there.
      ${pkgs.jq}/bin/jq -r '.env | to_entries[] | "\(.key)=\(.value | tostring)"' "$tmp/$id.json" > "$envFile.tmp"
      ${pkgs.coreutils}/bin/chmod 0600 "$envFile.tmp"
      ${pkgs.coreutils}/bin/mv -f "$envFile.tmp" "$envFile"

      # The data volume is this install's own folder under the unprivileged
      # account's persisted data domain; no record can name a host path.
      if [[ "$dry" == 1 ]]; then
        ${pkgs.coreutils}/bin/install -d -m 0700 "$dataDir/$id"
      else
        ${pkgs.coreutils}/bin/install -d -o "$user" -g "$group" -m 0700 "$dataDir/$id"
      fi
      if [[ "$kind" == "mcp" && "$dry" != 1 ]]; then
        ${pkgs.coreutils}/bin/install -d -m 0755 "$socketRoot"
        ${pkgs.coreutils}/bin/install -d -o "$user" -g "$group" -m 0700 "$socketRoot/$id"
      fi

      # Entry script: npm exec, pip --user, cargo install, or the OCI command.
      # Every argument is shell-quoted by jq, so a record cannot smuggle a
      # command into the script.
      entry=""
      if [[ "$kind" == "mcp" && $( ${pkgs.jq}/bin/jq -r .source "$tmp/$id.json") != "oci" ]]; then
        {
          # This is the launcher's own shell, not ours.
          # shellcheck disable=SC2016
          printf '#!/bin/sh\nset -eu\nexport HOME=/home/mcp\nexport PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"\n'
          # The launcher expands its own $HOME; shellcheck must not read ours.
          # shellcheck disable=SC2016
          src=$( ${pkgs.jq}/bin/jq -r .source "$tmp/$id.json")
          pkg=$( ${pkgs.jq}/bin/jq -r '.installRef | @sh' "$tmp/$id.json")
          cmd=$( ${pkgs.jq}/bin/jq -r '.command | map(@sh) | join(" ")' "$tmp/$id.json")
          # npm runs the server in the same exec: with a command, that program
          # from the package; without, the package's own bin.
          case "$src" in
            npm)
              if [[ -n "$cmd" ]]; then
                printf 'exec npm exec --yes --package=%s -- %s\n' "$pkg" "$cmd"
              else
                printf 'exec npm exec --yes -- %s\n' "$pkg"
              fi
              ;;
            pip) printf 'python -m pip install --no-cache-dir --user %s\n' "$pkg" ;;
            cargo) printf 'cargo install --locked --root "$HOME/.cargo" %s\n' "$pkg" ;;
          esac
          if [[ "$src" != npm ]]; then
            if [[ -n "$cmd" ]]; then
              printf 'exec %s\n' "$cmd"
            else
              # The program a pip or cargo package installs is, by convention,
              # its own name without the version pin.
              printf 'exec %s\n' "$( ${pkgs.jq}/bin/jq -r '.installRef | sub("==.*$"; "") | sub("@[^@]*$"; "") | @sh' "$tmp/$id.json")"
            fi
          fi
        } > "$launcherDir/entry.sh.tmp"
        ${pkgs.coreutils}/bin/chmod 0644 "$launcherDir/entry.sh.tmp"
        ${pkgs.coreutils}/bin/mv -f "$launcherDir/entry.sh.tmp" "$launcherDir/entry.sh"
        entry=/entry/entry.sh
      elif [[ "$kind" == "mcp" && $( ${pkgs.jq}/bin/jq -r '.command | length' "$tmp/$id.json") -gt 0 ]]; then
        {
          printf '#!/bin/sh\nexec %s\n' "$( ${pkgs.jq}/bin/jq -r '.command | map(@sh) | join(" ")' "$tmp/$id.json")"
        } > "$launcherDir/entry.sh.tmp"
        ${pkgs.coreutils}/bin/chmod 0644 "$launcherDir/entry.sh.tmp"
        ${pkgs.coreutils}/bin/mv -f "$launcherDir/entry.sh.tmp" "$launcherDir/entry.sh"
        entry=/entry/entry.sh
      fi

      # A stdio MCP is reached through a Unix socket: socat bridges the
      # container's stdio to it. The backend's stdio registry entry can name
      # this same socat binary with `UNIX-CONNECT` as a literal argument.
      socket=""
      if [[ "$kind" == "mcp" && $( ${pkgs.jq}/bin/jq -r .transport "$tmp/$id.json") == "stdio" ]]; then
        socket="$socketRoot/$id/mcp.sock"
        printf '#!/bin/sh\nexec %s UNIX-LISTEN:/socket/mcp.sock,fork,reuseaddr EXEC:%s\n' "$socat" "$entry" \
          > "$launcherDir/stdio.sh.tmp"
        ${pkgs.coreutils}/bin/chmod 0644 "$launcherDir/stdio.sh.tmp"
        ${pkgs.coreutils}/bin/mv -f "$launcherDir/stdio.sh.tmp" "$launcherDir/stdio.sh"
        entry=/entry/stdio.sh
      fi

      # One shaped Compose service per install, rendered by the SAME jq
      # generator the installed apps use. No record can add a key here: the
      # hardening fields are literals of this script.
      ${pkgs.jq}/bin/jq -c --arg id "$id" --arg kind "$kind" --arg entry "$entry" --arg uid "$uid" \
        --arg dataDir "$dataDir" --arg launcherDir "$launcherDir" --arg socat "$socat" \
        --arg socketDir "$socketRoot/$id" '
        . as $r
        | {
            image: $r.image,
            user: "\($uid):\($uid)",
            network_mode: "host",
            userns_mode: "keep-id",
            cap_drop: ["ALL"],
            security_opt: ["no-new-privileges"],
            command: (if $entry == "" then $r.command else [$entry] end),
            environment: ({
              LOSOS_STORE_ID: $r.id,
              LOSOS_STORE_KIND: $r.kind,
              HOME: (if $r.kind == "mcp" then "/home/mcp" else "/data" end),
              PATH: "/usr/local/bin:/usr/bin:/bin"
            } + (if $r.port != null then { PORT: ($r.port | tostring) } else {} end)),
            env_file: ["%d/store-values.env"],
            labels: {
              "losos.store.id": $r.id,
              "losos.store.kind": $r.kind
            },
            volumes: ([{
              type: "bind",
              source: "\($dataDir)/\($r.id)",
              target: (if $r.kind == "mcp" then "/home/mcp" else "/data" end)
            }]
              + (if $entry != "" then [{
                  type: "bind", source: $launcherDir, target: "/entry", read_only: true
                }] else [] end)
              + (if $socketDir != "" and ($r.kind == "mcp") and ($r.transport == "stdio") then [{
                  type: "bind", source: $socketDir, target: "/socket"
                }, {
                  type: "bind", source: $socat, target: $socat, read_only: true
                }] else [] end))
          }
      ' "$tmp/$id.json" > "$tmp/$id.compose.json"

      ${pkgs.jq}/bin/jq -r --arg appPrefix losos-store --arg release "$kind" --arg name "$id" \
        -f ${config.lososInternal.apps.quadletGenerator} "$tmp/$id.compose.json" > "$tmp/$unit.container"
      {
        printf '[Unit]\nDescription=LosOS store %s %s\nAfter=network-online.target\nWants=network-online.target\n' "$kind" "$id"
        ${pkgs.coreutils}/bin/cat ${config.lososInternal.apps.quadletService}
        printf 'LoadCredential=store-values.env:%s\n' "$envFile"
        printf '[Install]\nWantedBy=losos-store-quadlets.target\n'
      } >> "$tmp/$unit.container"
      ${pkgs.coreutils}/bin/mv -f "$tmp/$unit.container" "$qdir/$unit.container"

      # Discovery manifest: no values, no secrets. `registry` is shaped exactly
      # as backend/src/tag/mcps.rs::McpEntry expects, so the other worker can
      # read one file per install instead of parsing a unit.
      ${pkgs.jq}/bin/jq -c --arg unit "$unit.service" --arg container "$unit" --arg slug "$(printf '%s' "$id" | ${pkgs.coreutils}/bin/tr '_' '-')" \
        --arg socket "$socket" --arg socat "$socat" \
        '{
          id, name, kind, target, assistantSlug, transport,
          unit: $unit, container: $container,
          endpoint: (if .transport == "stdio" then "unix:\($socket)"
                     else "http://127.0.0.1:\(.port)" end),
          registry: {
            slug: $slug, display: .name, enabled: true, owner: "everyone",
            transport: (if .transport == "stdio" then {
              type: "stdio", command: $socat,
              args: ["-", "UNIX-CONNECT:\($socket)"]
            } else { type: "http", url: "http://127.0.0.1:\(.port)" } end)
          }
        }' "$tmp/$id.json" > "$tmp/$id.manifest.tmp"
      ${pkgs.coreutils}/bin/chmod 0644 "$tmp/$id.manifest.tmp"
      ${pkgs.coreutils}/bin/mv -f "$tmp/$id.manifest.tmp" "$manifestDir/$id.json"

      # A service's LAN port is opened the way an app's is: a Traefik route file
      # behind the same lan-only middleware, on a port of the apps' range.
      if [[ "$kind" == "service" ]]; then
        front=$( ${pkgs.jq}/bin/jq -r '.frontPort // empty' "$tmp/$id.json")
        port=$( ${pkgs.jq}/bin/jq -r '.port // empty' "$tmp/$id.json")
        route="$traefikDir/losos-store-$id.yml"
        if [[ -n "$front" && -n "$port" ]]; then
          ${pkgs.jq}/bin/jq -n --arg name "losos-store-$id" --arg ep "port-$front" --arg url "http://127.0.0.1:$port" '{
            http: {
              routers: { ($name): {
                entryPoints: [$ep], rule: "PathPrefix(`/`)",
                middlewares: ["lan-only@file"], service: $name
              } },
              services: { ($name): { loadBalancer: { servers: [{ url: $url }] } } }
            }
          }' > "$route.tmp"
          ${pkgs.coreutils}/bin/chmod 0644 "$route.tmp"
          ${pkgs.coreutils}/bin/mv -f "$route.tmp" "$route"
        else
          ${pkgs.coreutils}/bin/rm -f "$route"
        fi
      fi
    done

    # Anything whose record went away loses its unit, its credentials and its
    # manifest. A removed unit is stopped before its file is unlinked.
    for f in "$qdir"/*.container; do
      [[ -e "$f" ]] || continue
      base=$( ${pkgs.coreutils}/bin/basename "$f" .container)
      if ! printf '%s\n' "''${expected[@]}" | ${pkgs.gnugrep}/bin/grep -Fxq "$base.container"; then
        if [[ "$dry" != 1 ]]; then
          ${config.systemd.package}/bin/systemctl stop "$base.service" >/dev/null 2>&1 || ${pkgs.coreutils}/bin/true
        fi
        ${pkgs.coreutils}/bin/rm -f "$f"
        id=''${base#losos-store-mcp-}
        id=''${id#losos-store-service-}
        ${pkgs.coreutils}/bin/rm -rf "$state/credentials/$id" "$state/launchers/$id" \
          "$state/mcp/$id.json" "$state/services/$id.json" \
          "$traefikDir/losos-store-$id.yml"
      fi
    done

    if [[ "$dry" != 1 ]]; then
      ${config.systemd.package}/bin/systemctl daemon-reload
      for unit in "''${expected[@]}"; do
        ${config.systemd.package}/bin/systemctl restart "''${unit%.container}.service"
      done
    fi
    printf 'losos-store-sync: %s unit(s) generated\n' "''${#expected[@]}"

  '';

  storeRefuse = ip: ''
    ip${ip}tables -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
    ip${ip}tables -w -I INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset
  '';

in
{
  config = lib.mkMerge [
    (lib.mkIf cfg.enable {
      # The quadlet generator rides in the podman package (systemd.packages,
      # the NixOS Podman module's): every daemon-reload turns the .container
      # files into units.
      virtualisation.podman.enable = true;

      # The account: linger (a user manager from boot, without a login) and
      # a range of sub-ids of its own for the user namespace.
      users.users.${cfg.user} = {
        linger = true;
        subUidRanges = [
          {
            startUid = subIdBase.${cfg.user};
            count = 65536;
          }
        ];
        subGidRanges = [
          {
            startGid = subIdBase.${cfg.user};
            count = 65536;
          }
        ];
      };

      # The account's store and state directories, owned by it.
      systemd.tmpfiles.rules = [
        "d ${podmanHome} 0700 ${cfg.user} ${cfg.user} -"
        "d ${podmanHome}/storage 0700 ${cfg.user} ${cfg.user} -"
        "d /var/lib/losos-quadlets 0755 root root -"
        "d /var/lib/losos-quadlets/loaded 0755 root root -"
      ];

      lososInternal.quadlets.units = lib.mkMerge (
        (map (i: { ${i.unit} = "LosOS Login"; }) autheliaInstances)
        ++ (lib.optionals uiConverted [
          {
            losos-webui = "Admin pages";
          }
        ])
      );

      systemd.services = lib.mkMerge [
        {
          # What the account must own before anything starts: the images in
          # its store (as the account itself — the store is rootless's), and
          # the state directories of every converted service (the container
          # writes what its settings name, so the files it leaves are the
          # account's, not root's).
          losos-quadlet-prepare = {
            description = "Prepare the quadlets' Podman store and state";
            wantedBy = [ "multi-user.target" ];
            before =
              map (i: "${i.unit}.service") autheliaInstances
              ++ lib.optionals uiConverted [ "losos-webui.service" ];
            wants = [ "user@${toString sideUid}.service" ];
            after = [ "user@${toString sideUid}.service" ];
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
            };
            path = [
              pkgs.coreutils
              pkgs.util-linux
              podmanPkg
            ];
            script = ''
              export XDG_RUNTIME_DIR=${runtimeDir} CONTAINERS_STORAGE_CONF=${storageConf}
              ${lib.concatMapStrings (i: ''
                for d in ${i.stateDirs}; do
                  install -d -o ${cfg.user} -g ${cfg.user} "$d"
                done
              '') autheliaInstances}
              ${lib.concatMapStrings (img: ''
                if ! runuser -u ${cfg.user} -- ${podmanPkg}/bin/podman image exists "${img.imageRef}" 2> /dev/null; then
                  runuser -u ${cfg.user} -- ${podmanPkg}/bin/podman load --quiet --input "${img.archive}"
                fi
              '') images}
            '';
          };
        }

        # The native unit steps aside for the container one. Everything the
        # identity and Authelia modules hang off the unit's name (the
        # restarts of modules/identity.nix, the path unit that starts LosOS
        # Login once the first person exists) keeps working: the name stays.
        (lib.listToAttrs (
          map (i: lib.nameValuePair i.unit { enable = lib.mkForce false; }) autheliaInstances
        ))
      ];

      environment.etc = lib.mkMerge (
        (map (i: {
          "containers/systemd/${i.unit}.container".source = i.container;
        }) autheliaInstances)
        ++ (lib.optionals uiConverted [
          {
            "containers/systemd/losos-webui.container".source = webuiContainer;
          }
        ])
      );

      # The generated units into multi-user.target: the .container file's
      # [Install] alone does nothing until something enables the unit, and
      # the box has no hand to run `systemctl enable`.
      systemd.targets.multi-user.wants =
        map (i: "${i.unit}.service") autheliaInstances
        ++ lib.optionals uiConverted [ "losos-webui.service" ];

      # The front vhost hands the SPA's document root to the container and
      # keeps everything else: the LAN guard and the no-JavaScript
      # sub_filter (which run on the proxied response too), the server-level
      # headers, and the root for the locations that keep serving from the
      # store (/assets/, the handbook, the Git pages — all faster from the
      # host's own nginx than through the proxy).
      services.nginx.virtualHosts."losos-front".locations."/" = lib.mkIf uiConverted {
        proxyPass = "http://127.0.0.1:${toString cfg.uiPort}";
        tryFiles = lib.mkForce null;
      };
    })

    # The store reuses apps.nix's generator. A configuration that imports
    # this module on its own (nix/tests/quadlets.nix) has no generator and
    # simply runs no store quadlets. `? quadletGenerator` is not enough:
    # config carries every declared sub-option whether or not it has a
    # value, and reading one that was never defined throws.
    (lib.mkIf (storeCfg.enable && (options.lososInternal.apps.quadletGenerator.isDefined or false)) {
      virtualisation.podman.enable = true;

      lososInternal.store.syncScript = storeSync;

      # The account every store container runs as. mkDefault: on the
      # appliance modules/apps.nix declares the same uid/sub-id range, and
      # its definition must win rather than being concatenated twice.
      users.users.notshared = lib.mkDefault {
        linger = true;
        subUidRanges = [
          {
            startUid = 200000;
            count = 65536;
          }
        ];
        subGidRanges = [
          {
            startGid = 200000;
            count = 65536;
          }
        ];
      };
      users.groups.notshared = lib.mkDefault { };

      systemd.tmpfiles.rules = [
        "d ${storeCfg.stateDir} 0755 root root -"
        "d ${storeCfg.stateDir}/installed 0755 root root -"
        "d ${storeCfg.stateDir}/credentials 0700 root root -"
        "d ${storeCfg.stateDir}/mcp 0755 root root -"
        "d ${storeCfg.stateDir}/services 0755 root root -"
        "d ${storeCfg.stateDir}/launchers 0755 root root -"
        "d ${storeCfg.quadletDir} 0755 root root -"
        "d ${storeCfg.dataDir} 0755 notshared notshared -"
        "d /var/lib/losos-podman 0755 root root -"
        "d /var/lib/losos-podman/notshared 0700 notshared notshared -"
        "d /var/lib/losos-podman/notshared/storage 0700 notshared notshared -"
        "d /var/lib/losos-podman/notshared/projects 0700 notshared notshared -"
        "d /var/lib/losos-podman/notshared/loaded 0700 notshared notshared -"
      ];

      # The pool the generated units belong to, itself reachable from the
      # same multi-user.target the other quadlets use: `systemctl status
      # losos-store-quadlets.target` lists every store install.
      systemd.targets.losos-store-quadlets = {
        description = "Store-installed MCP servers and services, one quadlet each";
        wantedBy = [ "multi-user.target" ];
      };

      # A triggered path (lososd calls the script; the path unit catches a
      # record written some other way). Both run the same validation.
      systemd.services.losos-store-sync = {
        description = "Regenerate store quadlets from the records lososd wrote";
        wantedBy = [ "losos-store-quadlets.target" ];
        wants = [ "user@${toString storeUid}.service" ];
        after = [
          "network-online.target"
          "user@${toString storeUid}.service"
        ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = lib.getExe storeSync;
        };
      };
      systemd.paths.losos-store-watch = {
        description = "Watch the store's installed records";
        wantedBy = [ "multi-user.target" ];
        pathConfig = {
          PathChanged = [
            "${storeCfg.stateDir}/installed"
            "${storeCfg.stateDir}/installed.json"
            "${storeCfg.stateDir}/store.json"
          ];
          Unit = "losos-store-sync.service";
        };
      };

      # The script lososd runs from its install/remove flow, and the paths
      # it passes to the MCP registry worker. No secret is ever an env var
      # here: values live in the credential files the sync writes.
      systemd.services.lososd.environment = {
        LOSOS_STORE_SYNC_JOB = lib.getExe storeSync;
        LOSOS_STORE_STATE_DIR = storeCfg.stateDir;
        LOSOS_STORE_QUADLET_DIR = storeCfg.quadletDir;
        # lososd's own aggregate: `installed` is what an assistant's
        # store_installed_services tool lists.
        LOSOS_STORE_INSTALLED_FILE = "${storeCfg.stateDir}/store.json";
        LOSOS_STORE_INSTALLED_DIR = "${storeCfg.stateDir}/installed";
        LOSOS_STORE_MCP_DIR = "${storeCfg.stateDir}/mcp";
        LOSOS_STORE_SERVICES_DIR = "${storeCfg.stateDir}/services";
      };

      # An HTTP MCP listens on the host's network, so the firewall keeps
      # that range away from the LAN; the daemon reaches it on loopback.
      networking.firewall = lib.mkIf config.networking.firewall.enable {
        extraCommands = ''
          ${storeRefuse "4"}
          ${storeRefuse "6"}
        '';
        extraStopCommands = ''
          iptables -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
          ip6tables -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
        '';
      };

      assertions = [
        {
          assertion = storeCfg.mcpPorts.from <= storeCfg.mcpPorts.to && storeCfg.mcpPorts.from >= 1024;
          message = "losos.store.mcpPorts must start at 1024 or above, with `from` at most `to`.";
        }
        {
          assertion =
            storeCfg.mcpPorts.to < config.losos.apps.ports.from
            || storeCfg.mcpPorts.from > config.losos.apps.ports.to;
          message = "losos.store.mcpPorts overlaps the LAN range in losos.apps.ports.";
        }
        {
          assertion = lib.hasPrefix "/home/notshared/data/" storeCfg.dataDir;
          message = "losos.store.dataDir must be under notshared's persisted data domain.";
        }
        {
          assertion =
            lib.all (image: lib.any (host: lib.hasPrefix "${host}/" image) storeCfg.allowedRegistries)
              [
                storeCfg.mcpRuntimes.npm
                storeCfg.mcpRuntimes.pip
                storeCfg.mcpRuntimes.cargo
              ];
          message = "an MCP runtime image is not from an allowlisted registry.";
        }
      ];
    })
  ];
}
