# Backups to an S3 bucket, restoring them, and the boot-time wipe of an erase.
#
# lososd decides (backend/src/backup.rs, backend/src/erase.rs); this module
# provides what it starts. The two scripts are losos-project/common's backup
# module (losos.common.backup) with LosOS's folders and hooks; the put-back
# half of a restore is modules/backup-restore.nix. Three pieces:
#
#   losos-backup     a script lososd runs as a `systemd-run` transient unit
#                    (one unit per job, `losos-backup-<job>`). It dumps the
#                    databases, opens the fscrypt domain if sharing left it
#                    locked, and hands everything to restic, which encrypts it
#                    on the box before it goes to the bucket.
#   losos-restore    the same shape the other way: restic pulls the latest
#                    snapshot into a staging directory, the apps are stopped,
#                    the files and databases are put back, the apps start.
#   losos-factory-wipe.service
#                    runs early in the boot after an erase, when lososd has
#                    left a marker on /persist, and deletes the owner's data
#                    before any service that owns it has started
#                    (modules/factory-wipe.nix).
#
# WHY TRANSIENT UNITS AND NOT lososd ITSELF. lososd runs with ProtectHome=true
# (modules/daemon.nix) so a compromised request handler cannot read either
# data domain. A transient unit is started by PID 1 outside that sandbox, and
# the copy needs to read both. It also survives the lososd restart a rebuild
# causes, the same reason rebuilds run this way (backend/src/supervisor.rs).
#
# SECRETS. The bucket's keys are the credential `backup-bucket`, which lososd
# seals into the credential store when the owner saves the bucket
# (modules/credentials.nix); each job gets it as LoadCredentialEncrypted= and
# reads it from its own credential directory. The repository password is
# RESTIC_PASSWORD_FILE
# pointing at the recovery code (or, for a restore, at the code the owner
# typed, on /run). None of them is ever an argument, so none is in `ps` or the
# journal.
#
# WHY THE WIPE IS AT BOOT. On a running box LosOS Cloud, LosOS Repos, both
# Kubernetes instances and lososd itself hold files open in exactly the
# directories that have to go. Deleting them underneath live services leaves
# half-written state behind for whatever restarts first. Early in the next
# boot nothing has started yet: the unit is ordered before sysinit.target and
# before tmpfiles, so every service then finds an empty directory and sets
# itself up as on the first boot.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  enabled = config.losos.backend.package != null;
  fs = config.lososInternal.fscrypt;
  fscryptOn = config.losos.shared.fscrypt.enable || config.losos.kindashared.fscrypt.enable;
  k3s = config.services.k3s.enable;
  # pg_dump and pg_restore for a box that still runs PostgreSQL. Nothing
  # declares it any more, and its package option then has no value.
  pg =
    if config.services.postgresql.enable then
      config.services.postgresql.package
    else
      pkgs.postgresql_18;

  # The scripts' working directory (common's default): the job log, the
  # last report, and the staging directories. The wipe deletes it with the
  # rest, since a staging copy of the databases is the owner's data.
  inherit (config.losos.common.backup) workDir scripts;
  # What an erase gave up outside the box, as counts. The wipe keeps it
  # (modules/factory-wipe.nix), so the next owner (or the same one) can see
  # it happened.
  eraseDir = "/var/lib/losos-erase";

  # LosOS Cloud's database (modules/cloud.nix). SQLite in WAL mode: the live
  # file is copied with SQLite's own backup into the staging folder, and the
  # three files restic would read mid-write are left out of the copy.
  cloudDb = "/var/lib/losos-cloud/cloud.db";
  # LosOS Repos's records (modules/repos.nix), copied whole the same way.
  gitDb = "/var/lib/losos-repos/git.db";
  # LosOS Forum's boards, blogs and their keys (modules/forum.nix).
  forumDb = "/var/lib/losos-forum/forum.sqlite";
  proxyToken = toString config.losos.edgeGateway.tokenFile;
  # LosOS Mail's store (modules/mail.nix), when mail runs here. It sits
  # beside the shared folder, not inside it, so the folder's copy misses
  # it; RocksDB files copied under a running server need not agree with
  # each other, so the server stops for the moment a local copy takes.
  mail = config.lososInternal.mail.live;
  mailStore = "/home/shared/data/mail/store";

  # Opening the fscrypt domain for the length of a copy, and closing it again
  # only if it was closed before. Linux gives no ciphertext for a locked
  # fscrypt file (open() is ENOKEY), so there is no way to copy the domain
  # without its key; what keeps it encrypted is restic, which encrypts what
  # it read before it leaves the box. modules/fscrypt.nix owns the key; this
  # reuses its own snippet for putting it somewhere.
  domainFns = lib.concatMapStrings domainFnsOf domains + ''
    policies=()
    open_domains() {
      policies=()
      ${lib.concatMapStrings (d: ''
        open_domain_${d.user}
        if [ -n "$policy_${d.user}" ]; then
          policies+=("$policy_${d.user}")
        fi
      '') domains}
    }
    close_domains() {
      ${lib.concatMapStrings (d: "close_domain_${d.user}\n") domains}
    }
  '';
  # Both data domains: the shared one and kindashared's
  # (modules/fscrypt.nix), each opened and closed on its own.
  domains = lib.attrValues fs.domains;
  domainFnsOf =
    d:
    let
      u = d.user;
    in
    if d.enable then
      ''
        policy_${u}=""
        relock_${u}=0
        keydir_${u}=""
        open_domain_${u}() {
          local candidate
          candidate=${d.policyDirExpr}
          if [ ! -d "$candidate" ]; then
            return 0
          fi
          policy_${u}=$candidate
          if fscrypt status "$candidate" 2>/dev/null | grep -c '^Unlocked: *No' >/dev/null; then
            keydir_${u}=$(mktemp -d /run/losos-backup-key.XXXXXX)
            local key="$keydir_${u}/key"
            ${d.materialiseKeyTo ''"$key"''}
            fscrypt unlock "$candidate" --key="$key" --quiet
            rm -f "$key"
            relock_${u}=1
            echo "${"$"}{0##*/}: opened the ${u} folder for the copy"
          fi
        }
        close_domain_${u}() {
          if [ "$relock_${u}" = 1 ]; then
            fscrypt lock "$policy_${u}" --quiet \
              || echo "${"$"}{0##*/}: the ${u} folder could not be locked now (files open); it locks on the next boot" >&2
            relock_${u}=0
          fi
          if [ -n "$keydir_${u}" ]; then
            rm -rf "$keydir_${u}"
            keydir_${u}=""
          fi
        }
      ''
    else
      ''
        policy_${u}=""
        open_domain_${u}() {
          local candidate
          candidate="/persist/home/${u}/data/$(cat /etc/machine-id)/${u}"
          if [ -d "$candidate" ]; then
            policy_${u}=$candidate
          fi
        }
        close_domain_${u}() { :; }
      '';

  # Storage bought on the mesh (backup.rs, `BoughtStorage`) is a restic REST
  # repository behind the edge's backup door, and its credential holds no
  # secret, only the order (LOSOS_DOOR_ORDER). The door's password is made
  # here from the code file the job is given, as backup.rs's `door_secret`
  # does: the box's own code for a backup, the code the owner typed for a
  # restore, so a new box opens the old one's door with the old code.
  doorFn = ''
    if [ -n "''${LOSOS_DOOR_ORDER:-}" ]; then
      code=$(tr -d '[:space:]' < "''${RESTIC_PASSWORD_FILE:?}")
      export RESTIC_REST_USERNAME="$LOSOS_DOOR_ORDER"
      RESTIC_REST_PASSWORD=$(printf 'losos-backup-door\n%s\n%s' "$LOSOS_DOOR_ORDER" "$code" | sha256sum | cut -c1-64)
      export RESTIC_REST_PASSWORD
      unset code
    fi
  '';

  # What a restore stops and puts back besides the folders.
  restore = import ./backup-restore.nix {
    inherit
      lib
      domains
      mail
      k3s
      cloudDb
      gitDb
      forumDb
      mailStore
      proxyToken
      ;
    # The group LosOS Login's engine reads the people file as.
    peopleGroup =
      if config.losos.identity.engine == "losos-login" then "losos-login" else "authelia-losos";
  };

  # The databases and settings, into the staging folder the copy takes.
  prepare = ''
    mkdir -p "$stage/databases" "$stage/settings" "$stage/look" "$stage/identity" "$stage/git"

    if [ -f ${cloudDb} ]; then
      echo "backup: copying LosOS Cloud's database"
      sqlite3 ${cloudDb} ".backup '$stage/databases/cloud.db'"
    fi

    if [ -f ${gitDb} ]; then
      echo "backup: copying LosOS Repos's records"
      sqlite3 ${gitDb} ".backup '$stage/git/git.db'"
    fi

    # LosOS Sheets' workbooks (modules/sheets.nix) are SQLite in WAL mode
    # too, one file per workbook, so each gets SQLite's own consistent copy.
    if [ -d /var/lib/losos-sheets ]; then
      echo "backup: copying LosOS Sheets' workbooks"
      mkdir -p "$stage/sheets"
      for db in /var/lib/losos-sheets/*.db; do
        [ -f "$db" ] || continue
        sqlite3 "$db" ".backup '$stage/sheets/$(basename "$db")'"
      done
    fi

    # LosOS Forum (modules/forum.nix), one SQLite file in WAL mode.
    if [ -f ${forumDb} ]; then
      echo "backup: copying LosOS Forum and the blogs"
      mkdir -p "$stage/forum"
      sqlite3 ${forumDb} ".backup '$stage/forum/forum.sqlite'"
    fi

    if [ -f /etc/nixos/modules/overrides.nix ]; then
      cp /etc/nixos/modules/overrides.nix "$stage/settings/overrides.nix"
    fi
    for f in look.json background.img; do
      if [ -f "/var/lib/losos/$f" ]; then
        cp "/var/lib/losos/$f" "$stage/look/$f"
      fi
    done
    # The people who sign in (modules/identity.nix): names, groups and
    # password hashes.
    if [ -f /var/lib/losos-identity/users.yml ]; then
      cp /var/lib/losos-identity/users.yml "$stage/identity/users.yml"
    fi
    if [ -s ${lib.escapeShellArg proxyToken} ]; then
      cp ${lib.escapeShellArg proxyToken} "$stage/identity/proxy-token"
    fi

    ${lib.optionalString mail ''
      if [ -d ${mailStore} ]; then
        echo "backup: copying LosOS Mail, which pauses for the copy"
        mail_was_up=0
        if systemctl is-active --quiet losos-mail.service; then
          mail_was_up=1
          systemctl stop losos-mail.service
        fi
        cp -a --reflink=auto ${mailStore} "$stage/mail" || copied=no
        if [ "$mail_was_up" = 1 ]; then
          systemctl start losos-mail.service || true
        fi
        if [ "''${copied:-}" = no ]; then
          echo "backup: LosOS Mail could not be copied" >&2
          exit 1
        fi
      fi
    ''}
  '';
in
{
  # The credential store every secret here lives in, the wipe, and the
  # scripts.
  imports = [
    ./credentials.nix
    ./factory-wipe.nix
    "${import ../nix/common.nix}/modules/backup"
  ];

  config = lib.mkIf enabled {
    losos.common.backup = {
      enable = true;
      variables = [ "LOSOS_DOOR_ORDER" ];
      # Where everything lives. Absolute, because restic stores absolute
      # paths and a restore puts each one back where it came from.
      paths = [
        "/var/lib/losos-cloud"
        "/var/lib/losos-repos"
        "/var/lib/losos-sheets"
        "/var/lib/losos-forum"
      ];
      exclude = [
        cloudDb
        "${cloudDb}-wal"
        "${cloudDb}-shm"
        "/var/lib/losos-cloud/.previews"
        "/var/lib/losos-cloud/*/uploads"
        "/var/lib/losos-sheets/*.db"
        "/var/lib/losos-sheets/*.db-wal"
        "/var/lib/losos-sheets/*.db-shm"
        forumDb
        "${forumDb}-wal"
        "${forumDb}-shm"
      ];
      extraPackages = [
        pkgs.sqlite
        pg
      ]
      ++ lib.optional fscryptOn fs.package
      ++ lib.optional k3s pkgs.cri-tools;
      hooks = {
        preamble = domainFns;
        credential = doorFn;
        inherit prepare;
        # Both data domains go with the copy, opened for it if they were
        # locked, and are closed again on the way out.
        open = ''
          open_domains
          paths+=("''${policies[@]}")
        '';
        close = "close_domains";
        inherit (restore) stopped putBack;
      };
      restore = { inherit (restore) stopUnits; };
    };

    systemd.services.lososd.environment = {
      LOSOS_BACKUP_SCRIPT = lib.getExe scripts.backup;
      LOSOS_RESTORE_SCRIPT = lib.getExe scripts.restore;
      LOSOS_BACKUP_DIR = workDir;
      LOSOS_ERASE_GRACE_SECS = toString (config.losos.reset.graceMinutes * 60);
      LOSOS_ERASE_REPORT = "${eraseDir}/report.json";
    };

    # The bucket's keys, set by the owner on the Backups pane and sealed by
    # lososd. An older build kept them as plaintext beside the bucket's JSON.
    losos.credentials.entries.backup-bucket = {
      app = "backup";
      description = "The keys of the bucket backups go to, as the owner typed them.";
      pane = "/settings/backup";
      legacy = [ "/var/secrets/losos-backup.env" ];
    };

    systemd.tmpfiles.rules = [ "d ${eraseDir} 0700 root root -" ];
  };
}
