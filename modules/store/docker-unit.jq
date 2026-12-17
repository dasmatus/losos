# The systemd unit of one store service on its account's rootless Docker
# (modules/docker.nix), from the record store/record.jq normalised. The unit
# runs as docker-<account> and talks to that account's daemon alone; the
# container keeps the store's invariants (host network, no capability, no
# new privileges, one data folder) and reads its values from the unit's
# credential file, never from this text.
#
# $account, $data (the install's folder), $env (the credential file) and
# $docker (the client) come from losos-store-sync. Every word that reaches
# ExecStart was checked by record.jq; here it is only quoted for systemd.
# `%d` (the unit's credential folder) is the one specifier left to systemd.
def word:
  "\"" + (if . == "%d/store-values.env" then . else gsub("%"; "%%") | gsub("\\$"; "$$") end) + "\"";
. as $r
| "losos-store-service-\($r.id)" as $name
| "/run/losos-docker/\($account)" as $run
| [
    $docker, "run", "--rm", "--name", $name, "--network", "host",
    "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
    "--env-file", "%d/store-values.env",
    "--env", "LOSOS_STORE_ID=\($r.id)", "--env", "LOSOS_STORE_KIND=service",
    "--env", "HOME=/data"
  ]
  + (if $r.port != null then ["--env", "PORT=\($r.port)"] else [] end)
  + [
    "--label", "losos.store.id=\($r.id)", "--label", "losos.store.kind=service",
    # Under krun (modules/docker.nix) the service is a virtual machine:
    # one vCPU and 512 MiB for a two-core 4 GiB box. runc ignores both.
    "--annotation", "krun.cpus=1", "--annotation", "krun.ram_mib=512",
    "--volume", "\($data):/data", $r.image
  ]
  + $r.command
| map(word) | join(" ") as $run_line
| [
    "[Unit]",
    "Description=LosOS store service \($r.id)",
    "Requires=losos-docker-\($account).service",
    "After=losos-docker-\($account).service network-online.target",
    "Wants=network-online.target",
    "",
    "[Service]",
    "User=docker-\($account)",
    "Group=docker-\($account)",
    "Environment=DOCKER_HOST=unix://\($run)/docker.sock",
    "Environment=DOCKER_CONFIG=\($run)/client",
    "LoadCredential=store-values.env:\($env)",
    "ExecStartPre=-\($docker | word) rm --force \($name | word)",
    "ExecStart=\($run_line)",
    "ExecStop=\($docker | word) stop \($name | word)",
    "Restart=on-failure",
    "RestartSec=10",
    "TimeoutStartSec=15min",
    "",
    "[Install]",
    "WantedBy=losos-store-quadlets.target"
  ]
| join("\n")
