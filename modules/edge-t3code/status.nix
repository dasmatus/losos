# Where T3 Code on an edge stands, in /run/losos-t3code/status.json, which
# the registrar passes on to the listed boxes (edge/registrar/src/t3code/
# status.rs). The one program outside the sandbox that reads what T3 says:
#
#   losos-t3code: starting | connected | failed     the unit's own words
#   Code: ABCD-EFGH                                 a sign-in code
#
# T3 is not trusted. A line counts only when all of it is one of these, no
# other byte of it is kept, and the file is made here from the parts. A line
# that never ends is cut, and what changes too often waits.
#
# The file is written whole beside its place and moved there. A code is in
# it only while it can be used: the next word takes it away. The journal
# says that a code waits, not which.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  gateway = config.losos.edgeGateway;
  folder = "/run/losos-t3code";
  said = "${folder}/said";

  read = pkgs.writeShellScript "losos-t3code-status" ''
    set -u
    export LC_ALL=C
    shown=
    put() {
      [ "$1$2" != "$shown" ] || return 0
      if [ -n "$2" ]; then
        printf '{"state":"%s","code":"%s"}\n' "$1" "$2"
      else
        printf '{"state":"%s"}\n' "$1"
      fi >${folder}/status.json.new
      mv -f ${folder}/status.json.new ${folder}/status.json
      shown=$1$2
      echo "T3 Code: $1"
      sleep 0.2
    }

    [ -e ${folder}/status.json ] || put starting ""
    # Opened to write as well, so it does not end when T3 does.
    exec 3<>${said}
    while IFS= read -r -n 512 -u 3 line; do
      line=''${line%$'\r'}
      if [[ $line =~ ^"losos-t3code: "(starting|connected|failed)$ ]]; then
        put "''${BASH_REMATCH[1]}" ""
      elif [[ $line =~ ^"Code: "([A-Z0-9]{4}-[A-Z0-9]{4})$ ]]; then
        put waiting "''${BASH_REMATCH[1]}"
      fi
    done
  '';
in
{
  config = lib.mkIf (gateway.enable && gateway.t3code.enable) {
    systemd.tmpfiles.rules = [ "p ${said} 0660 root losos-t3code - -" ];

    systemd.services.losos-t3code-status = {
      description = "Read where T3 Code's sign-in stands";
      wantedBy = [ "multi-user.target" ];
      after = [ "systemd-tmpfiles-setup.service" ];
      path = [ pkgs.coreutils ];
      serviceConfig = {
        ExecStart = read;
        Restart = "always";
        RestartSec = 1;
        UMask = "0027";
        # Root by name only: it owns the folder and may do nothing else.
        CapabilityBoundingSet = "";
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ReadWritePaths = [ folder ];
        ProtectHome = true;
        PrivateTmp = true;
        PrivateDevices = true;
        PrivateNetwork = true;
        PrivateIPC = true;
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectKernelLogs = true;
        ProtectControlGroups = true;
        ProtectClock = true;
        ProtectHostname = true;
        ProtectProc = "invisible";
        RestrictAddressFamilies = [ "AF_UNIX" ];
        RestrictNamespaces = true;
        LockPersonality = true;
        MemoryDenyWriteExecute = true;
        SystemCallArchitectures = "native";
        SystemCallFilter = [
          "@system-service"
          "~@privileged"
        ];
        # T3 may write as fast as it likes.
        CPUQuota = "10%";
        MemoryMax = "64M";
        TasksMax = 16;
      };
    };
  };
}
