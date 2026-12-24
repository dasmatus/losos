# One store MCP server as a shaped Compose service, for quadlet-text.nix. No
# record can add a key here: the hardening fields are literals of this file.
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
      LOSOS_STORE_KIND: "mcp",
      HOME: "/home/mcp",
      PATH: "/usr/local/bin:/usr/bin:/bin"
    } + (if $r.port != null then { PORT: ($r.port | tostring) } else {} end)),
    env_file: ["%d/store-values.env"],
    labels: {
      "losos.store.id": $r.id,
      "losos.store.kind": "mcp"
    },
    volumes: ([{
      type: "bind",
      source: "\($data)/\($r.id)",
      target: "/home/mcp"
    }]
      + (if $entry != "" then [{
          type: "bind", source: $launcherDir, target: "/entry", read_only: true
        }] else [] end)
      + (if $r.transport == "stdio" then [{
          type: "bind", source: $socketDir, target: "/socket"
        }, {
          type: "bind", source: $socat, target: $socat, read_only: true
        }] else [] end))
  }
