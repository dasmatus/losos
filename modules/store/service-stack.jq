# The stack file of one store service (modules/stacks.nix), from the record
# store/record.jq normalised. The service keeps the store's invariants: the
# host network of its account's Docker, no capability, one data folder. That
# nothing in it gains a privilege is the daemon's setting (modules/docker.nix).
#
# $traits (store/image-traits.jq), $data (the install's folder) and $names
# (the Swarm name of each secret, which holds the hash of its value) come
# from store/service-stack.nix. `docker stack deploy` reads `$NAME` as a
# variable of its shell, so every `$` is doubled.
def literal: walk(if type == "string" then gsub("\\$"; "$$") else . end);
. as $r
| ($r.env | with_entries(select(.key | IN($traits.secrets[]) | not) | .value |= tostring)) as $plain
| {
    networks: { host: { external: true, name: "host" } },
    secrets: ($names | with_entries(.value = { name: .value, file: "./secret-\(.key)" })),
    services: {
      service: ({
        image: $r.image,
        networks: ["host"],
        cap_drop: ["ALL"],
        environment: ({ LOSOS_STORE_ID: $r.id, LOSOS_STORE_KIND: "service", HOME: "/data" }
          + (if $r.port != null then { PORT: ($r.port | tostring) } else {} end)
          + $plain + $traits.env
          + ($names | with_entries(.value = "/run/secrets/\(.key)" | .key += "_FILE"))),
        labels: { "losos.store.id": $r.id, "losos.store.kind": "service" },
        volumes: [{ type: "bind", source: $data, target: $traits.target }],
        secrets: [$names | keys[] | { source: ., target: ., mode: 292 }],
        deploy: {
          replicas: 1,
          restart_policy: { condition: "any", delay: "10s" },
          # It holds a port of the box and a data folder: the old copy stops
          # before the new one starts.
          update_config: { order: "stop-first", failure_action: "rollback", monitor: "15s" },
          rollback_config: { order: "stop-first", monitor: "5s" }
        }
      }
      + (if $traits.user != null then { user: $traits.user } else {} end)
      + (if $traits.health != null then { healthcheck: $traits.health } else {} end)
      + (($r.command + $traits.command) | if length > 0 then { command: . } else {} end))
    }
  }
| literal
