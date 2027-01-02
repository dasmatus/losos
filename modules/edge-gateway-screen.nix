# The gateway's screen, tty1: where its page is, and what that page asks for.
#
# Before the first administrator it shows the setup code. Whoever reaches a
# new gateway first needs it, so being on the same network is not enough to
# take one. Afterwards it says who set the gateway up and when, and shows the
# manage key, the way back in for somebody standing at the machine.
#
# The registrar writes all three files (edge/registrar/src/server/manage/):
# `setup-code` exists only while there is no administrator.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  edge = config.losos.edgeGateway;
  stateDir = "/var/lib/losos-registrar";

  screen = pkgs.writeShellApplication {
    name = "losos-edge-screen";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gawk
      pkgs.gnugrep
      pkgs.iproute2
      pkgs.jq
    ];
    text = ''
      code=${stateDir}/setup-code
      key=${stateDir}/manage-key
      admins=${stateDir}/admins.json
      uplink=${lib.escapeShellArg edge.uplink.configFile}

      addresses() {
        ip -4 -o addr show scope global 2>/dev/null \
          | awk '{ split($4, a, "/"); print a[1] }' \
          | grep -Ev '^(10\.0\.2\.|169\.254\.)' || true
      }
      page() {
        printf '      %s\n' ${lib.escapeShellArg "${edge.lan.url}/manage/"}
        for ip in $(addresses); do
          printf '      http://%s:%s/manage/\n' "$ip" ${toString edge.registrarApiPort}
        done
      }
      # Who made the first account, for an owner who finds it taken.
      first_admin() {
        jq -r '.admins | to_entries[] | select(.value.addedBy == "setup")
          | "  Set up by \(.key) on \(.value.addedAt | todate | .[0:10])."' \
          "$admins" 2>/dev/null || true
      }
      draw() {
        printf '\033[2J\033[H'
        printf '\n  LosOS edge gateway\n\n'
        if [ -s "$code" ]; then
          printf '  Set it up in a browser on the same network:\n\n'
          page
          printf '\n  The page asks for this code:\n\n      %s\n' "$(cat "$code")"
        elif [ -s "$key" ]; then
          printf '  Open this in a browser on the same network:\n\n'
          page
          printf '\n'
          first_admin
          printf '  If nobody can sign in, use the manage key:\n\n'
          printf '      %s\n' "$(tr -d '\n' < "$key" | fold -w 16 | paste -sd ' ')"
        else
          printf '  The gateway is still starting.\n'
        fi
        printf '\n'
        if [ -s "$uplink" ]; then
          printf '  Boxes here are relayed through a hub.\n'
        else
          printf '  Boxes on this network find the gateway on their own.\n'
          printf '  To reach them from anywhere, set a hub on that page.\n'
        fi
        printf '\n  This machine has no console login and no SSH.\n'
      }
      # What is drawn depends on the addresses (DHCP arrives some seconds
      # after boot) and these files. Under errexit a test that fails inside
      # the substitution must still leave it with status 0.
      state() {
        addresses
        cat "$code" "$key" 2>/dev/null || true
        first_admin
        [ ! -s "$uplink" ] || echo hub
      }
      last=""
      while true; do
        now="$(state)"
        if [ "$now" != "$last" ]; then
          draw
          last="$now"
        fi
        sleep 5
      done
    '';
  };
in
{
  config = lib.mkIf edge.appliance.enable {
    # Only errors of the kernel and of systemd reach the console: the rest
    # landed on top of the screen.
    boot.consoleLogLevel = lib.mkDefault 3;
    boot.kernelParams = [ "systemd.show_status=error" ];
    systemd.services.losos-edge-screen = {
      description = "Show the gateway's web UI and its code or key on tty1";
      wantedBy = [ "multi-user.target" ];
      after = [
        "systemd-user-sessions.service"
        "systemd-vconsole-setup.service"
        "losos-registrar.service"
      ];
      serviceConfig = {
        ExecStart = lib.getExe screen;
        Restart = "always";
        RestartSec = 2;
        StandardInput = "tty";
        StandardOutput = "tty";
        StandardError = "journal";
        TTYPath = "/dev/tty1";
        TTYReset = true;
        TTYVHangup = true;
        TTYVTDisallocate = true;
      };
    };
    # A VM's host can choose the setup code, for a screen nobody sees:
    #   -smbios type=11,value=io.systemd.credential:losos.edge-setup-code=ABCD-2345
    # Whoever sets those strings can already set root's password. The
    # registrar reads it only while there is no administrator.
    systemd.services.losos-registrar.serviceConfig.ImportCredential = "losos.edge-setup-code";
  };
}
