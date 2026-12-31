# The restore's own half of modules/backup.nix: what is stopped before
# anything goes back, and how the staged databases, the two data domains,
# LosOS Mail and the box's settings are put back once common's restore
# (losos.common.backup) has put the folders back.
{
  lib,
  domains,
  mail,
  cloudTables,
  gitDb,
  forumDb,
  mailStore,
  proxyToken,
  # losos-app-pool (modules/apps/pool.nix), or null in a VM test without it.
  appPool,
}:

let
  # The group LosOS Login reads the people file as.
  peopleGroup = "losos-login";
  mailPlanMarker = "/home/shared/data/mail/plan.sha256";
  # What Turso and SQLite keep beside a file of tables, and the file. A
  # file kept from before Turso (`.before-turso`) is the owner's and stays.
  sides = [
    ""
    "-wal"
    "-shm"
    "-tshm"
    ".turso"
  ];
in
{
  inherit sides;

  stopUnits = [
    # The photo pass opens Cloud's tables too; its timer first.
    "losos-cloud-photos.timer"
    "losos-cloud-photos.service"
    "losos-cloud.service"
    "losos-repos.service"
    "losos-sheets.service"
    "losos-forum.service"
  ]
  ++ lib.optional mail "losos-mail.service";

  stopped = lib.optionalString (appPool != null) ''
    # The apps' volumes open with the code the restore replaces.
    if ! ${lib.getExe appPool} home "''${RESTIC_PASSWORD_FILE:?}"; then
      echo "restore: not every app's files could be brought back from the other boxes; nothing was changed" >&2
      exit 1
    fi
  ''
  + ''
    # A backup from before the rename holds LosOS Git's state under its old
    # name; it goes back under the new one.
    if [ ! -d "$out/var/lib/losos-repos" ] && [ -d "$out/var/lib/losos-git" ]; then
      echo "restore: putting back /var/lib/losos-repos (from the pre-rename backup)"
      mv "$out/var/lib/losos-git" "$out/var/lib/losos-repos"
    fi
    # What a backup does not hold is deleted, so the files kept from before
    # Turso join it first: one from an older build knows nothing of them.
    if [ -d "$out/var/lib/losos-forum" ]; then
      for kept in ${forumDb}.before-turso*; do
        [ ! -e "$kept" ] || cp -a --update=none "$kept" "$out/var/lib/losos-forum/"
      done
    fi
  '';

  putBack = ''
    ${lib.concatMapStrings (db: ''
      if [ -f "$staged/databases/${baseNameOf db}" ]; then
        echo "restore: putting back LosOS Cloud's ${baseNameOf db}"
        rm -f ${toString (map (end: db + end) sides)}
        install -m 0600 "$staged/databases/${baseNameOf db}" ${db}
        chown --reference=/var/lib/losos-cloud ${db}
      fi
    '') cloudTables}

    if [ -s "$staged/git/git.db" ]; then
      echo "restore: putting back LosOS Repos's records"
      # Without the mark the server takes the file over again, which a
      # backup of an older build needs.
      rm -f ${gitDb}-wal ${gitDb}-shm ${gitDb}-tshm ${gitDb}.turso
      # losos-repos's uid and gid (modules/repos.nix).
      install -m 0600 -o 1003 -g 1003 "$staged/git/git.db" ${gitDb}
    fi

    if [ -d "$staged/sheets" ]; then
      echo "restore: putting back LosOS Sheets' workbooks"
      mkdir -p /var/lib/losos-sheets
      # Without the mark, LosOS Sheets checks a workbook again: the backup
      # may come from a build that kept it in SQLite.
      rm -f /var/lib/losos-sheets/*.db-* /var/lib/losos-sheets/*.db.turso
      for db in "$staged"/sheets/*.db; do
        [ -f "$db" ] || continue
        name=$(basename "$db")
        install -m 0600 "$db" "/var/lib/losos-sheets/$name"
        chown --reference=/var/lib/losos-sheets "/var/lib/losos-sheets/$name"
      done
    fi

    if [ -s "$staged/forum/forum.sqlite" ]; then
      echo "restore: putting back LosOS Forum and the blogs"
      mkdir -p /var/lib/losos-forum
      rm -f ${toString (map (end: forumDb + end) sides)}
      install -m 0600 "$staged/forum/forum.sqlite" ${forumDb}
      chown --reference=/var/lib/losos-forum ${forumDb}
    fi

    if systemctl is-active --quiet postgresql.service; then
      for dump in "$staged"/databases/*.pgdump; do
        [ -e "$dump" ] || continue
        db=$(basename "$dump" .pgdump)
        if runuser -u postgres -- psql -tAc "select 1 from pg_database where datname = '$db'" | grep -cx 1 >/dev/null; then
          echo "restore: loading the $db database"
          runuser -u postgres -- pg_restore --clean --if-exists --dbname="$db" < "$dump"
        else
          echo "restore: this box has no $db database; skipped" >&2
        fi
      done
    fi

    ${lib.concatMapStrings (d: ''
      shopt -s nullglob
      sources=("$out"/persist/home/${d.user}/data/*/${d.user})
      shopt -u nullglob
      if [ "''${#sources[@]}" -gt 0 ]; then
        open_domain_${d.user}
        if [ -n "$policy_${d.user}" ]; then
          echo "restore: putting back the ${d.user} folder"
          rsync -aHAX --numeric-ids --delete "''${sources[0]}/" "$policy_${d.user}/"
        else
          echo "restore: the ${d.user} folder is not set up on this box yet; skipped" >&2
        fi
        close_domain_${d.user}
      fi
    '') domains}

    ${lib.optionalString mail ''
      if [ -d "$staged/mail" ]; then
        echo "restore: putting back LosOS Mail"
        mkdir -p ${mailStore}
        rsync -aHAX --numeric-ids --delete "$staged/mail/" ${mailStore}/
        chown -R shared:shared ${mailStore}
        # The restored settings may be older than this build's plan:
        # the next start applies it again.
        rm -f ${mailPlanMarker}
      fi
    ''}
    for f in look.json background.img; do
      if [ -f "$staged/look/$f" ]; then
        install -m 0600 "$staged/look/$f" "/var/lib/losos/$f"
      fi
    done
    if [ -s "$staged/identity/users.yml" ]; then
      install -D -m 0640 "$staged/identity/users.yml" /var/lib/losos-identity/users.yml
      chgrp ${peopleGroup} /var/lib/losos-identity/users.yml 2>/dev/null || true
    fi
    if [ -s "$staged/identity/proxy-token" ]; then
      install -D -m 0600 "$staged/identity/proxy-token" ${lib.escapeShellArg proxyToken}
    fi
    # The code that opened this backup becomes the box's code, so the box
    # keeps the identity the backup had and its next backup goes to the
    # same repository.
    install -D -m 0600 "''${RESTIC_PASSWORD_FILE:?}" /var/secrets/losos-recovery-code
    ${lib.optionalString (appPool != null) "${lib.getExe appPool} out"}
    if [ -f "$staged/settings/overrides.nix" ]; then
      install -m 0600 "$staged/settings/overrides.nix" "$dir/restored-overrides.nix"
    fi
  '';
}
