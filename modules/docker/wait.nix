# Shell for a unit that talks to rootless Docker right after it starts: the
# daemon's unit counts as started before its socket answers. Waiting on the
# daemon's own unit instead would fail its dependents for good whenever a slow
# first start is retried. Needs coreutils on the unit's path, and DOCKER_HOST.
#
# curl asks, not the docker client: on a slow box that client alone took so
# much of the processor that containerd missed its 15 seconds to start.
pkgs: ''
  tries=0
  until [ -S "''${DOCKER_HOST#unix://}" ] && \
    ${pkgs.curl}/bin/curl -fsS --unix-socket "''${DOCKER_HOST#unix://}" \
      http://docker/_ping >/dev/null 2>&1; do
    tries=$((tries + 1))
    if [ "$tries" -ge 150 ]; then
      echo "Docker has not answered for five minutes" >&2
      exit 1
    fi
    sleep 2
  done
''
