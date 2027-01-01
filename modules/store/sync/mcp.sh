# losos-store-sync, part two (modules/store/sync.nix): one MCP server's
# launcher and its .container file. It reads $id, $data and $unit and sets
# $socket for a server reached through one.

# What one server is made of, as one word: another word means a restart.
mcp_sum() {
  { cat "$qdir/$unit.container" "$state/credentials/$id/env" "$state/launchers/$id"/*.sh 2> /dev/null || true; } | sha256sum
}

# The launcher expands its own $HOME, so it is written unexpanded.
# shellcheck disable=SC2016
mcp_unit() {
  local envDir="$state/credentials/$id" launcherDir="$state/launchers/$id"
  local envFile="$envDir/env" entry src pkg cmd
  mkdir -p "$envDir" "$launcherDir"
  chmod 0700 "$envDir"

  # Secrets go here, never into a unit file. systemd's LoadCredential puts
  # this file in the unit's own credential directory, and Podman reads it as
  # an env file there.
  jq -r '.env | to_entries[] | "\(.key)=\(.value | tostring)"' "$tmp/$id.json" > "$envFile.tmp"
  chmod 0600 "$envFile.tmp"
  mv -f "$envFile.tmp" "$envFile"

  if [[ "$dry" != 1 ]]; then
    install -d -m 0755 "$socketRoot"
    install -d -o notshared -g notshared -m 0700 "$socketRoot/$id"
  fi

  # Entry script: npm exec, pip --user, cargo install, or the OCI command.
  # Every argument is shell-quoted by jq, so a record cannot smuggle a
  # command into the script.
  entry=""
  if [[ $(jq -r .source "$tmp/$id.json") != "oci" ]]; then
    {
      printf '#!/bin/sh\nset -eu\nexport HOME=/home/mcp\nexport PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"\n'
      src=$(jq -r .source "$tmp/$id.json")
      pkg=$(jq -r '.installRef | @sh' "$tmp/$id.json")
      cmd=$(jq -r '.command | map(@sh) | join(" ")' "$tmp/$id.json")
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
          printf 'exec %s\n' "$(jq -r '.installRef | sub("==.*$"; "") | sub("@[^@]*$"; "") | @sh' "$tmp/$id.json")"
        fi
      fi
    } > "$launcherDir/entry.sh.tmp"
    chmod 0644 "$launcherDir/entry.sh.tmp"
    mv -f "$launcherDir/entry.sh.tmp" "$launcherDir/entry.sh"
    entry=/entry/entry.sh
  elif [[ $(jq -r '.command | length' "$tmp/$id.json") -gt 0 ]]; then
    {
      printf '#!/bin/sh\nexec %s\n' "$(jq -r '.command | map(@sh) | join(" ")' "$tmp/$id.json")"
    } > "$launcherDir/entry.sh.tmp"
    chmod 0644 "$launcherDir/entry.sh.tmp"
    mv -f "$launcherDir/entry.sh.tmp" "$launcherDir/entry.sh"
    entry=/entry/entry.sh
  fi

  # A stdio MCP is reached through a Unix socket: socat bridges the
  # container's stdio to it. The backend's stdio registry entry can name
  # this same socat binary with `UNIX-CONNECT` as a literal argument.
  if [[ $(jq -r .transport "$tmp/$id.json") == "stdio" ]]; then
    socket="$socketRoot/$id/mcp.sock"
    printf '#!/bin/sh\nexec %s UNIX-LISTEN:/socket/mcp.sock,fork,reuseaddr EXEC:%s\n' "$socat" "$entry" \
      > "$launcherDir/stdio.sh.tmp"
    chmod 0644 "$launcherDir/stdio.sh.tmp"
    mv -f "$launcherDir/stdio.sh.tmp" "$launcherDir/stdio.sh"
    entry=/entry/stdio.sh
  fi

  jq -c --arg entry "$entry" --arg uid "$ownerUid" --arg data "$data" \
    --arg launcherDir "$launcherDir" --arg socat "$socat" --arg socketDir "$socketRoot/$id" \
    -f "$mcpServiceJq" "$tmp/$id.json" > "$tmp/$id.compose.json"

  jq -r --arg appPrefix losos-store --arg release mcp --arg name "$id" \
    -f "$quadletJq" "$tmp/$id.compose.json" > "$tmp/$unit.container"
  {
    printf '[Unit]\nDescription=LosOS store mcp %s\nAfter=network-online.target user@%s.service\nWants=network-online.target user@%s.service\n' "$id" "$ownerUid" "$ownerUid"
    cat "$serviceLines"
    printf 'LoadCredential=store-values.env:%s\n' "$envFile"
    printf '[Install]\nWantedBy=losos-store-quadlets.target\n'
  } >> "$tmp/$unit.container"
  mv -f "$tmp/$unit.container" "$qdir/$unit.container"
}
