# The parts of LosOS the console panel (modules/console.nix) lists, and the
# shell that reads whether each is running, starting or stopped.
{ config, lib }:

let
  # The parts of LosOS the panel lists, in this order, where this box runs
  # them. `after` is a file the unit waits for on purpose: LosOS Login
  # starts only once the claim has written the first person
  # (modules/identity.nix), so before that it is left out rather than
  # shown as starting for ever.
  modules =
    lib.filter
      (
        m:
        # A quadlet's unit (lososInternal.quadlets, modules/quadlets.nix) is
        # generated at boot and is no systemd.services entry, but the part is
        # real all the same.
        (config.systemd.services ? ${m.unit} && config.systemd.services.${m.unit}.enable)
        || config.lososInternal.quadlets.units ? ${m.unit}
      )
      [
        {
          unit = "lososd";
          label = "Admin pages";
        }
        {
          unit = "nginx";
          label = "Web server";
        }
        {
          unit = "losos-login";
          label = "LosOS Login";
          after = "/var/lib/losos-identity/users.yml";
        }
        {
          unit = "losos-cloud";
          label = "LosOS Cloud";
        }
        {
          unit = "losos-repos";
          label = "LosOS Repos";
        }
        {
          unit = "dendrite";
          label = "LosOS Chat";
        }
        {
          unit = "losos-mail";
          label = "LosOS Mail";
        }
      ];
in
''
  # unit|label|the file it waits for, one per part of LosOS.
  modules=(${lib.escapeShellArgs (map (m: "${m.unit}|${m.label}|${m.after or ""}") modules)})

  # running, starting or stopped, for one unit. lososd crashing at every
  # start is `active` for a moment each time, so a unit systemd has
  # restarted three times or more counts as stopped until it has stayed
  # up for 15 s, and one restarted once or twice as starting.
  state_of() {
    local unit=$1 active=''' restarts=0 since=0 k v now
    while IFS='=' read -r k v; do
      case $k in
        ActiveState) active=$v ;;
        NRestarts) restarts=''${v:-0} ;;
        ActiveEnterTimestampMonotonic) since=''${v:-0} ;;
      esac
    done < <(systemctl show "$unit" -p ActiveState -p NRestarts -p ActiveEnterTimestampMonotonic 2>/dev/null)
    now=$(awk '{ printf "%d", $1 * 1000000 }' /proc/uptime)
    case $active in
      active)
        if (( restarts >= 3 && now - since < 15000000 )); then
          echo stopped
        elif (( restarts > 0 && now - since < 15000000 )); then
          echo starting
        else
          echo running
        fi
        ;;
      failed) echo stopped ;;
      *) if (( restarts >= 3 )); then echo stopped; else echo starting; fi ;;
    esac
  }

  # The parts as rows: the running ones three to a row (+), then one row
  # for each starting (*) or stopped (-) one. Sets `parts`, `control`
  # (lososd's state), `starting` and `stopped`.
  check() {
    parts=()
    control=running
    starting=0
    stopped=0
    local -a up=()
    local m unit label after state
    for m in "''${modules[@]}"; do
      IFS='|' read -r unit label after <<<"$m"
      if [ -n "$after" ] && [ ! -e "$after" ]; then continue; fi
      state=$(state_of "$unit")
      [ "$unit" = lososd ] && control=$state
      case $state in
        running) up+=("$label") ;;
        starting)
          parts+=("*$label: starting")
          starting=1
          ;;
        stopped)
          parts+=("-$label: not running")
          stopped=1
          ;;
      esac
    done
    local -a running=()
    local i j line
    for ((i = 0; i < ''${#up[@]}; i += 3)); do
      line=''${up[i]}
      for ((j = i + 1; j < i + 3 && j < ''${#up[@]}; j++)); do
        line+="  ·  ''${up[j]}"
      done
      running+=("+$line")
    done
    parts=("''${running[@]}" "''${parts[@]}")
  }
''
