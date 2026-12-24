# Shell for a unit that talks to rootless Docker right after it starts: the
# daemon's unit counts as started before its socket answers. Waiting on the
# daemon's own unit instead would fail its dependents for good whenever a slow
# first start is retried. Needs docker and coreutils on the unit's path, and
# DOCKER_HOST.
''
  tries=0
  until docker info >/dev/null 2>&1; do
    tries=$((tries + 1))
    if [ "$tries" -ge 150 ]; then
      echo "Docker has not answered for five minutes" >&2
      exit 1
    fi
    sleep 2
  done
''
