# What another part of the box may know about an install. `registry` is
# shaped exactly as backend/src/tag/mcps.rs::McpEntry expects, so its reader
# takes one file per install instead of parsing a unit.
{
  id, name, kind, target, assistantSlug, transport,
  unit: $unit, container: $container,
  endpoint: (if .transport == "stdio" then "unix:\($socket)"
             else "http://127.0.0.1:\(.port)" end),
  registry: {
    slug: $slug, display: .name, enabled: true, owner: "everyone",
    transport: (if .transport == "stdio" then {
      type: "stdio", command: $socat,
      args: ["-", "UNIX-CONNECT:\($socket)"]
    } else { type: "http", url: "http://127.0.0.1:\(.port)" } end)
  }
}
