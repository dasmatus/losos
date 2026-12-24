# LosOS Repos: the box's own Git server (`losos-repos`, backend/src/forge/, a
# binary of lososd's crate).
#
# One service, on the host, as its own user:
#
#   /run/losos-repos/http.sock   nginx's way in (modules/containers.nix,
#                              `/repos/`). The only listener that believes the
#                              person LosOS Login names in the
#                              X-Losos-Cloud-* headers (modules/app-sign-in.nix),
#                              so it is 0660 and nginx is the only other
#                              member of the group.
#   127.0.0.1:3000             tokens only, never the headers. lososd keeps
#                              the configuration repository and makes
#                              computers' tokens through it with the admin
#                              token LosOS Repos writes on its first start
#                              (/var/lib/losos-repos/admin-token, read by
#                              lososd as root).
#
# Repositories are bare, at /var/lib/losos-repos/repositories/<owner>/<name>.git,
# and the accounts, tokens and repository records are one file beside them,
# git.db, which only the server writes (Turso's engine). The server takes
# in every repository it finds without a record.
# Issues are the tracker's (backend/src/forge/tracker/): every repository
# issue becomes one on start, and LosOS Cloud's boards are taken in once
# (`importBoards`).
#
# /var/lib is on /persist through impermanence's whole-/var entry, so
# nothing else is listed for it.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.repos;
  chat = config.losos.chat;
  # People of other boxes sign in with their chat address: LosOS Repos asks
  # their box who a token belongs to (backend/src/forge/matrix.rs). The
  # boxes of this LAN, or any server once this box's chat has a public name.
  chatOutside = chat.federation.enable && !lib.hasSuffix ".local" chat.serverName;
  pkg = config.losos.backend.package;
  on = cfg.enable && pkg != null;

  stateDir = "/var/lib/losos-repos";
  # Literals, repeated in modules/containers.nix (the socket) and
  # modules/config-repo.nix (the port, the token file): nothing off the box
  # ever sees either, so they are not options.
  socket = "/run/losos-repos/http.sock";
  port = 3000;
  # The internal socket's directory: losos-repos and the losos-repos-peers
  # group (Mesh CI's user) may enter it, nobody else.
  peersDir = "/run/losos-repos-peers";
  # LosOS Repos's uid and gid; its repositories keep this owner.
  id = 1003;

  git = pkgs.gitMinimal;
  hooks = pkgs.callPackage ./repos/speedrun-hook.nix {
    inherit git stateDir;
    inherit (cfg) speedrun;
  };
  # LosOS Git's state, carried over once under the new name. /var/lib is
  # whole-/var persisted, so this is a rename on the same filesystem;
  # it runs only while the old directory is there and the new one has
  # no repositories or database yet, so a fresh box and every later
  # boot skip it. The service's StateDirectory may already have made
  # the (empty) new directory; the guard is on its contents.
  moveStateDir = pkgs.writeShellScript "losos-repos-migrate" ''
    old=/var/lib/losos-git
    new=/var/lib/losos-repos
    [ -d "$old" ] || exit 0
    if [ -e "$new/repositories" ] || [ -e "$new/git.db" ]; then
      exit 0
    fi
    install -d -m 0700 -o losos-repos -g losos-repos "$new"
    for f in "$old"/.[!.]* "$old"/*; do
      [ -e "$f" ] || continue
      mv "$f" "$new"/
    done
    chown -R ${toString id}:${toString id} -- "$new"
    rmdir "$old" 2>/dev/null || true
    echo "losos-repos: moved /var/lib/losos-git to /var/lib/losos-repos" >&2
  '';
  # Repositories an older start or the import left owned by someone else.
  ownRepositories = pkgs.writeShellScript "losos-repos-own" ''
    if [ -d ${stateDir}/repositories ]; then
      chown -R ${toString id}:${toString id} -- ${stateDir}/repositories
    fi
  '';
  # LosOS Cloud's boards, taken into the issue tracker once
  # (backend/src/forge/tracker/boards.rs): a board becomes a project, its
  # columns the workflow, its cards issues, and a card that stood for a
  # repository's issue moves that issue instead of making a second one.
  # cloud.db is LosOS Cloud's, so a consistent copy is taken as its owner
  # for losos-repos to read, and removed after.
  # Once `boards/import.json` says complete this does nothing.
  boardsDir = "${stateDir}/boards";
  importBoards = pkgs.writeShellApplication {
    name = "losos-repos-boards-import";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gnugrep
      pkgs.util-linux
      pkgs.sqlite
      pkgs.bash
    ];
    text = ''
      db=/var/lib/losos-cloud/cloud.db
      out=${boardsDir}
      [ -f "$db" ] || exit 0
      if grep -qs '"complete": true' "$out/import.json"; then
        exit 0
      fi
      install -d -m 0700 -o losos-repos -g losos-repos ${stateDir}
      # Root touches no path either account chose: each half works as its
      # own account, and the copy goes from one to the other by a pipe.
      as_owner() {
        setpriv --reuid "$(stat -c %u -- "$db")" --regid "$(stat -c %g -- "$db")" \
          --clear-groups --no-new-privs -- "$@"
      }
      as_repos() { runuser -u losos-repos -- "$@"; }
      work=$(as_owner mktemp -d /var/tmp/losos-boards.XXXXXX)
      trap 'as_owner rm -rf -- "$work"; as_repos rm -f -- "$out/cloud.db"' EXIT
      # SQLite's own copy, as LosOS Cloud may be writing with SQLite.
      as_owner sqlite3 "$db" ".backup '$work/cloud.db'"
      as_repos mkdir -p -- "$out"
      # shellcheck disable=SC2016
      as_owner cat -- "$work/cloud.db" | as_repos bash -c 'cat > "$1"' - "$out/cloud.db"
      as_repos ${pkg}/bin/losos-repos import-boards \
        --state-dir ${stateDir} --from "$out/cloud.db" --report "$out/import.json"
    '';
  };
in
{
  config = lib.mkIf on {
    users.groups.losos-repos.gid = id;
    users.groups.losos-repos-peers = { };
    systemd.tmpfiles.rules = [ "d ${peersDir} 0750 losos-repos losos-repos-peers - -" ];
    users.users.losos-repos = {
      uid = id;
      group = "losos-repos";
      isSystemUser = true;
      description = "LosOS Repos";
    };
    # The socket's group: nginx and nobody else.
    users.users.${config.services.nginx.user} = lib.mkIf config.services.nginx.enable {
      extraGroups = [ "losos-repos" ];
    };

    systemd.services.losos-repos-migrate = {
      description = "Carry LosOS Git's state into LosOS Repos";
      wantedBy = [ "multi-user.target" ];
      before = [ "losos-repos.service" ];
      unitConfig.ConditionPathExists = "/var/lib/losos-git";
      serviceConfig = {
        Type = "oneshot";
        ExecStart = "${moveStateDir}";
        UMask = "0077";
      };
    };

    systemd.services.losos-repos-boards-import = {
      description = "Carry LosOS Cloud's boards into LosOS Repos's issues";
      wantedBy = [ "multi-user.target" ];
      # The records may still be in the old folder.
      after = [ "losos-repos-migrate.service" ];
      before = [ "losos-repos.service" ];
      unitConfig.ConditionPathExists = "/var/lib/losos-cloud/cloud.db";
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe importBoards;
        UMask = "0077";
      };
    };

    systemd.services.losos-repos = {
      description = "LosOS Repos";
      # The pre-rename name; `systemctl restart losos-git` keeps working.
      aliases = [ "losos-git.service" ];
      wantedBy = [ "multi-user.target" ];
      # An import that fails does not hold the repositories back.
      wants = [
        "losos-repos-migrate.service"
        "losos-repos-boards-import.service"
      ];
      after = [
        "network.target"
        "losos-repos-migrate.service"
        "losos-repos-boards-import.service"
      ];
      # nginx opens the socket; it waits for nothing of ours to start.
      before = lib.optional config.services.nginx.enable "nginx.service";
      # curl asks the box's code model for LosOS Reviewer.
      path = [
        git
        pkgs.curl
      ];
      # LosOS Reviewer's model and switches: modules/repos-ai-env.nix.
      environment = {
        RUST_LOG = "info";
        # Seed LosOS Repos with the box's own source (backend/src/forge/seed.rs).
        # Absent in tests, so they never fetch the upstream repository.
        LOSOS_REPOS_SEED_URL = "https://github.com/dasmatus/losos.git";
      }
      // import ./repos-ai-env.nix { inherit config lib; };
      # Keep trying: on the first switch from an older generation the old
      # pod can hold port 3000 for a moment.
      startLimitIntervalSec = 0;
      serviceConfig = {
        User = "losos-repos";
        Group = "losos-repos";
        ExecStartPre = [ "+${ownRepositories}" ];
        ExecStart = lib.escapeShellArgs (
          [
            "${pkg}/bin/losos-repos"
            "serve"
            "--state-dir"
            stateDir
            "--socket"
            socket
            "--listen"
            "127.0.0.1:${toString port}"
            "--git"
            "${git}/bin/git"
          ]
          # Every repository's history in a speedrun store, the `.git` its
          # export (backend/src/forge/store.rs), imported on the first start.
          ++ lib.optionals (cfg.speedrun != null) [
            "--speedrun"
            (lib.getExe cfg.speedrun)
            "--hooks"
            "${hooks}"
          ]
          ++ [
            # Mesh CI reads commits and writes checks here; the directory gates.
            "--internal-socket"
            "${peersDir}/internal.sock"
            # Pushes and pull requests, for Mesh CI (modules/ci.nix), if there.
            "--events-socket"
            "/run/losos-ci-events/events.sock"
            "--matrix-server-name"
            chat.serverName
          ]
          # Repository rooms in LosOS Chat (modules/chat.nix).
          ++ lib.optionals config.lososInternal.chat [
            "--events-socket"
            "/run/losos-repos-chat/events.sock"
          ]
          ++ lib.optional config.losos.cloud.mesh.selfSigned "--matrix-self-signed"
          ++ lib.optional cfg.site.requireSignIn "--require-sign-in"
          ++ lib.optional (cfg.site.defaultPrivate == "public") "--public-by-default"
          ++ lib.optional cfg.site.pushCreate "--push-create"
        );
        Restart = "on-failure";
        RestartSec = "2s";
        StateDirectory = "losos-repos";
        StateDirectoryMode = "0700";
        RuntimeDirectory = "losos-repos";
        # nginx (in the group) has to reach the socket inside.
        RuntimeDirectoryMode = "0750";
        ReadWritePaths = [ peersDir ];
        UMask = "0077";

        NoNewPrivileges = true;
        CapabilityBoundingSet = "";
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        ProtectProc = "invisible";
        RestrictAddressFamilies = [
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
        ];
        # People reach it through nginx's socket, lososd on 127.0.0.1, and
        # LosOS Reviewer asks the model on 127.0.0.1. The only other address
        # it dials is a chat server's, to ask who signs in with a chat
        # address: a GET of a fixed path, never with code in it
        # (backend/src/forge/matrix.rs), and never this box itself.
        IPAddressDeny = lib.mkIf (!chatOutside) "any";
        IPAddressAllow = [
          "localhost"
          "10.0.0.0/8"
          "172.16.0.0/12"
          "192.168.0.0/16"
          "fc00::/7"
        ];
        RestrictNamespaces = true;
        RestrictRealtime = true;
        RestrictSUIDSGID = true;
        LockPersonality = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
      };
    };
  };
}
