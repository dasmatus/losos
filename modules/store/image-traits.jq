# What the box knows about the images the store offers, by name and for any
# tag. With no capability their entry script cannot change user, so they
# start as the image's own. A database takes a password from a file, a port
# from a setting, and has a command that says whether it answers. A service
# with a page listens where its record says (backend/store-core/src/page.rs).
#
# The rest of the list is backend/store-core/data/services.json ($listed),
# which says the same of each image: its folder, user, settings and port.
# `{secret}` in a setting is $made, a value this install alone has.
#
# In: a record store/record.jq normalised. Out:
#   user     the user in the image, or null for the image's own
#   target   where the data folder goes
#   env      settings the box sets
#   secrets  the record's values that go in as a file (`NAME_FILE`)
#   command  words after the record's own
#   health   the check, or null: the image's own, if it has one
def official: sub("^docker\\.io/"; "") | sub("^library/"; "") | sub("@.*$"; "") | sub(":.*$"; "");
def given($names): . as $r | [$names[] | select($r.env[.] != null and ($r.env[.] | tostring) != "")];
def check($words): {
  test: (["CMD"] + $words), interval: "30s", timeout: "10s", retries: 5, start_period: "300s"
};
. as $r
| ($r.image | official) as $name
| ($name | split("/") | last) as $app
| { user: null, target: "/data", env: {}, secrets: [], command: [], health: null }
| if $name == "postgres" then
    ($r.port // 5432 | tostring) as $port
    | .user = "postgres"
    | .env = { PGDATA: "/data/pgdata", PGPORT: $port }
    | .secrets = ($r | given(["POSTGRES_PASSWORD"]))
    | .health = check(["pg_isready", "-h", "127.0.0.1", "-p", $port])
  elif $name == "redis" then
    ($r.port // 6379 | tostring) as $port
    | .user = "redis"
    | .command = (if ($r.command | length) == 0 then ["--port", $port] else [] end)
    | .health = check(["redis-cli", "-p", $port, "ping"])
  elif $name == "mariadb" or $name == "mysql" then
    ($r.port // 3306 | tostring) as $port
    | .user = "mysql"
    | .target = "/var/lib/mysql"
    | .env = { MYSQL_TCP_PORT: $port }
    | .secrets = ($r | given(["MYSQL_ROOT_PASSWORD", "MYSQL_PASSWORD"]
        + (if $name == "mariadb" then ["MARIADB_ROOT_PASSWORD", "MARIADB_PASSWORD"] else [] end)))
    | .health = check([(if $name == "mariadb" then "mariadb-admin" else "mysqladmin" end),
        "ping", "-h", "127.0.0.1", "-P", $port])
  elif $app == "jellyfin" or $app == "home-assistant" then .target = "/config"
  elif $app == "grafana" then
    .user = "472"
    | .target = "/var/lib/grafana"
    | .env = { GF_SERVER_HTTP_PORT: ($r.port // 13000 | tostring) }
  elif $app == "navidrome" then .env = { ND_PORT: ($r.port // 4533 | tostring) }
  elif $app == "node-red" then .user = "node-red"
  elif $app == "prometheus" then
    .user = "nobody"
    | .target = "/prometheus"
    | .command = (if ($r.command | length) == 0 then [
        "--config.file=/etc/prometheus/prometheus.yml",
        "--storage.tsdb.path=/prometheus",
        "--web.listen-address=:\($r.port // 9090)"
      ] else [] end)
  elif $app == "syncthing" then
    .user = "1000"
    | .target = "/var/syncthing"
    | .env = { STGUIADDRESS: "0.0.0.0:\($r.port // 8384)" }
  else
    ([$listed[] | select(.image == $name)] | first | .start // null) as $start
    | if $start == null then .
      else
        ($r.port // $start.port | tostring) as $port
        | def filled: gsub("\\{port\\}"; $port) | gsub("\\{secret\\}"; $made);
        .user = $start.user
        | .target = $start.folder
        | .env = (($start.env // {}) | map_values(filled))
        | .command = (if ($r.command | length) == 0 then [($start.command // [])[] | filled] else [] end)
      end
  end
