# The restore's own half of modules/backup.nix: what is stopped before
# anything goes back, and how the staged databases, the two data domains,
# LosOS Mail and the box's settings are put back once common's restore
# (losos.common.backup) has put the folders back.
{
  lib,
  domains,
  mail,
  k3s,
  cloudDb,
  gitDb,
  forumDb,
  mailStore,
  proxyToken,
  peopleGroup,
}:

let
  # The local cluster's containerd (modules/cluster.nix, `localCriSocket`),
  # not rke2's: the box's own pods are the ones holding the app data.
  localCri = "unix:///run/containerd/containerd.sock";
  mailPlanMarker = "/home/shared/data/mail/plan.sha256";
in
{
  stopUnits = [
    "losos-cloud.service"
    "losos-repos.service"
    "losos-sheets.service"
    "losos-forum.service"
  ]
  ++ lib.optional mail "losos-mail.service"
  ++ [ "k3s.service" ];

  stopped = ''
    ${lib.optionalString k3s ''
      # Stopping k3s leaves its pods running; stop them through the
      # runtime so nothing writes while the files are swapped.
      crictl --runtime-endpoint ${localCri} pods --quiet \
        | xargs -r crictl --runtime-endpoint ${localCri} stopp || true
    ''}
    # A backup from before the rename holds LosOS Git's state under its old
    # name; it goes back under the new one.
    if [ ! -d "$out/var/lib/losos-repos" ] && [ -d "$out/var/lib/losos-git" ]; then
      echo "restore: putting back /var/lib/losos-repos (from the pre-rename backup)"
      mv "$out/var/lib/losos-git" "$out/var/lib/losos-repos"
    fi
  '';

  putBack = ''
    if [ -f "$staged/databases/cloud.db" ]; then
      echo "restore: putting back LosOS Cloud's database"
      rm -f ${cloudDb}-wal ${cloudDb}-shm
      install -m 0600 "$staged/databases/cloud.db" ${cloudDb}
      chown --reference=/var/lib/losos-cloud ${cloudDb}
    fi

    if [ -s "$staged/git/git.db" ]; then
      echo "restore: putting back LosOS Repos's records"
      rm -f ${gitDb}-wal ${gitDb}-shm
      # losos-repos's uid and gid (modules/repos.nix).
      install -m 0600 -o 1003 -g 1003 "$staged/git/git.db" ${gitDb}
    fi

    if [ -d "$staged/sheets" ]; then
      echo "restore: putting back LosOS Sheets' workbooks"
      mkdir -p /var/lib/losos-sheets
      rm -f /var/lib/losos-sheets/*.db-wal /var/lib/losos-sheets/*.db-shm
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
      rm -f ${forumDb}-wal ${forumDb}-shm
      install -m 0600 "$staged/forum/forum.sqlite" ${forumDb}
      chown --reference=/var/lib/losos-forum ${forumDb}
    fi

    # A backup from before LosOS Repos holds Forgejo's folder and database
    # and no git.db. Both go back as Forgejo left them, LosOS Repos's own
    # records go, and LosOS Repos's import (modules/repos.nix) carries them
    # over again, as it did on the upgrade.
    legacy=0
    if [ ! -s "$staged/git/git.db" ] && [ -d "$out/var/lib/forgejo" ]; then
      legacy=1
      echo "restore: this backup is from before LosOS Repos; putting back Forgejo's data to import"
      mkdir -p /var/lib/forgejo
      rsync -aHAX --numeric-ids --delete "$out/var/lib/forgejo/" /var/lib/forgejo/
      rm -rf /var/lib/losos-repos/repositories /var/lib/losos-repos/forgejo
      rm -f ${gitDb} ${gitDb}-wal ${gitDb}-shm
      if [ -s "$staged/databases/forgejo.pgdump" ]; then
        if systemctl is-active --quiet postgresql.service; then
          echo "restore: loading Forgejo's database for the import"
          runuser -u postgres -- dropdb --if-exists forgejo
          runuser -u postgres -- createdb forgejo
          runuser -u postgres -- pg_restore --no-owner --dbname=forgejo < "$staged/databases/forgejo.pgdump"
        else
          echo "restore: Forgejo's database needs Postgres, which this box no longer runs; only its repositories come back" >&2
        fi
      fi
    fi

    if systemctl is-active --quiet postgresql.service; then
      for dump in "$staged"/databases/*.pgdump; do
        [ -e "$dump" ] || continue
        db=$(basename "$dump" .pgdump)
        [ "$db" = forgejo ] && continue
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
    if [ -f "$staged/settings/overrides.nix" ]; then
      install -m 0600 "$staged/settings/overrides.nix" "$dir/restored-overrides.nix"
    fi
    if [ "$legacy" = 1 ]; then
      echo "restore: carrying Forgejo's records into LosOS Repos"
      systemctl start losos-repos-forgejo-import.service \
        || echo "restore: the import did not finish; LosOS Repos tries it again when it next starts" >&2
    fi
  '';
}
