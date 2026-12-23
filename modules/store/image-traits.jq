# What the box knows about the store's own database images, by name and for
# any tag. With no capability their entry script cannot change user, so they
# start as the image's own; they take a password from a file, a port from
# a setting, and have a command that says whether they answer.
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
  else . end
