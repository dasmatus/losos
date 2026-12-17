# hivemind and the box's own certificates (modules/public-tls.nix), for
# edge failover (edge/registrar/src/failover.rs): while a busy home box's
# people are sent to a standby, the edge passes their TLS through to it, so
# the standby must answer at the home's names with the home's certificate.
#
# `losos-hivemind-tls` (root) does both halves on each run:
#   * this box's certificates for its own names go to
#     /var/lib/losos-hivemind/tls-own/<name>/, the hivemind user's alone,
#     which losos-hivemind sends to every paired box over the sealed link
#     (backend/hivemind-server/src/held_tls.rs);
#   * what paired boxes sent (tls-held/<name>/, kept only while this box
#     shares its storage) is checked: a DNS name that is not one of this
#     box's own, a certificate valid for it, the key that goes with it.
#     Each that passes goes into the live certificates nginx answers with,
#     and its name into `heldFile`, which losos-public-tls adds to the
#     names the heartbeat says this box ends TLS for.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  hive = config.losos.hivemind;
  tls = config.losos.edgeGateway.tlsPassthrough;
  proxy = config.losos.edgeGateway;
  on =
    hive.enable
    && hive.package != null
    && proxy.tunnel.enable
    && tls.enable
    && config.services.nginx.enable;
  lib' = import ./public-tls-lib.nix { inherit lib; };
  inherit (lib') state namesFile live;
  heldFile = "${state}/held";
  hiveState = "/var/lib/losos-hivemind";
  nginxGroup = config.services.nginx.group;

  sync = pkgs.writeShellApplication {
    name = "losos-hivemind-tls";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.diffutils
      pkgs.gnugrep
      pkgs.openssl
    ];
    text = ''
      # Nothing to share or hold before this box's own TLS has started.
      [ -d ${state} ] || exit 0
      host='^([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$'
      mapfile -t own < <(
        { printf '%s\n' ${lib.escapeShellArg proxy.hostname}; cat ${namesFile} 2>/dev/null || true; } |
          tr '[:upper:]' '[:lower:]' | grep -E "$host" | sort -u || true
      )
      mine() { printf '%s\n' "''${own[@]}" | grep -qxF "$1"; }
      # A certificate in $1 for $2 that is valid now, with its own key.
      fits() {
        [ -s "$1/fullchain.pem" ] && [ -s "$1/key.pem" ] &&
          openssl x509 -in "$1/fullchain.pem" -noout -checkend 0 >/dev/null 2>&1 &&
          openssl x509 -in "$1/fullchain.pem" -noout -checkhost "$2" 2>/dev/null | grep -q 'does match' &&
          [ "$(openssl x509 -in "$1/fullchain.pem" -noout -pubkey | sha256sum)" = \
            "$(openssl pkey -in "$1/key.pem" -pubout 2>/dev/null | sha256sum)" ]
      }

      # This box's own, for losos-hivemind to share.
      install -d -o losos-hivemind -g losos-hivemind -m 0700 ${hiveState}/tls-own
      for dir in ${hiveState}/tls-own/*/; do
        [ -d "$dir" ] || continue
        mine "$(basename "$dir")" || rm -rf "$dir"
      done
      for name in "''${own[@]}"; do
        fits ${live}/"$name" "$name" || continue
        to=${hiveState}/tls-own/$name
        install -d -o losos-hivemind -g losos-hivemind -m 0700 "$to"
        for f in key.pem fullchain.pem; do
          cmp -s ${live}/"$name"/$f "$to/$f" ||
            install -o losos-hivemind -g losos-hivemind -m 0600 ${live}/"$name"/$f "$to/$f"
        done
      done

      # What paired boxes sent, for nginx once it checks out.
      held=""
      for dir in ${hiveState}/tls-held/*/; do
        [ -d "$dir" ] || continue
        name=$(basename "$dir")
        grep -Eq "$host" <<<"$name" || continue
        mine "$name" && continue
        fits "$dir" "$name" || continue
        to=${live}/$name
        install -d -m 0750 -g ${nginxGroup} "$to"
        cmp -s "$dir/key.pem" "$to/key.pem" ||
          install -m 0640 -g ${nginxGroup} "$dir/key.pem" "$to/key.pem"
        cmp -s "$dir/fullchain.pem" "$to/fullchain.pem" ||
          install -m 0644 "$dir/fullchain.pem" "$to/fullchain.pem"
        held="$held$name"$'\n'
      done
      printf '%s' "$held" > ${heldFile}.new
      if cmp -s ${heldFile}.new ${heldFile}; then
        rm -f ${heldFile}.new
      else
        mv ${heldFile}.new ${heldFile}
        echo "losos-hivemind-tls: holding certificates for: $(printf '%s' "$held" | tr '\n' ' ')"
      fi
    '';
  };
in
{
  config = lib.mkIf on {
    systemd.services.losos-hivemind-tls = {
      description = "Share this box's certificates with paired boxes, and hold theirs";
      after = [
        "losos-public-tls.service"
        "losos-hivemind.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe sync;
        PrivateTmp = true;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        # Either may not exist yet on a box that just booted.
        ReadWritePaths = [
          "-${state}"
          "-${hiveState}"
        ];
      };
    };
    systemd.timers.losos-hivemind-tls = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "2min";
        OnUnitActiveSec = "2min";
      };
    };
    systemd.paths.losos-hivemind-tls = {
      wantedBy = [ "paths.target" ];
      pathConfig.PathChanged = "${hiveState}/tls-held";
    };
    # A new held name reaches the heartbeat's list within seconds.
    systemd.paths.losos-public-tls.pathConfig.PathChanged = [ heldFile ];
  };
}
