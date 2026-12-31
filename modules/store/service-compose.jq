# The Compose file of a store service as the Store has it, which an
# administrator can open and change (backend/src/store/service_editor.rs).
# Shaped by losos-app-shape it runs like service-stack.jq's stack.
#
# In: a record store/record.jq normalised, and $traits as
# store/image-traits.jq gives them. A secret is a file beside this one.
. as $r
| ($r.env | with_entries(select(.key | IN($traits.secrets[]) | not))) as $plain
| {
    "x-losos": (if $r.port != null and $r.frontPort != null then { port: $r.port } else null end),
    services: {
      service: ({ image: $r.image, user: $traits.user }
        + { command: (($r.command + $traits.command) | if length > 0 then . else null end) }
        + {
          environment: (({ HOME: "/data" }
              + (if $r.port != null then { PORT: $r.port } else {} end)
              + $plain + $traits.env
              + ($traits.secrets | map({ key: "\(.)_FILE", value: "/run/secrets/\(.)" }) | from_entries))
            | map_values(tostring)),
          volumes: ["data:\($traits.target)"],
          secrets: ($traits.secrets | if length > 0 then . else null end),
          healthcheck: $traits.health
        }
        | with_entries(select(.value != null)))
    },
    volumes: { data: {} },
    secrets: ($traits.secrets | if length > 0
      then map({ key: ., value: { file: "./\(.)" } }) | from_entries else null end)
  }
| with_entries(select(.value != null))
