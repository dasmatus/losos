# What the T3 Code machine runs (guest.nix): `losos-t3-worker` on port 80,
# which starts the agents the edge's T3 Code asks for. The edge gets in
# through the box's tunnel and has to prove itself first
# (edge/registrar/src/t3code/).
#
# The secret for that comes on the cloud-init disk, as a comment above the
# document (secret.nix). It is read from the disk at every boot, because
# cloud-init reads its document only once and the box's token can change.
#
# The worker is root and starts every session as `coder`, with a few chosen
# variables. On a t3os `coder` may become root with sudo, so an agent can
# read the secret if it wants to. That gains it this machine and no more: the
# secret is this box's alone, the box's token cannot be made from it, and the
# edge takes nothing a worker says on trust (backend/t3-agent/src/files/).
# Whoever holds the secret could answer in the worker's place, and would see
# what the agents beside it here can read anyway.
let
  # LosOS's front for Claude Code, then the folders t3os puts on the path of
  # its shells, in its order, and the system's.
  path = builtins.concatStringsSep ":" [
    "/usr/local/lib/losos-t3code/agents"
    "/home/coder/.local/bin"
    "/home/coder/.local/share/vite-plus/bin"
    "/home/coder/.local/share/pnpm/bin"
    "/home/coder/.bun/bin"
    "/home/coder/.opencode/bin"
    "/home/coder/.vite-plus/bin"
    "/usr/local/bin"
    "/usr/bin"
    "/bin"
  ];
in
{
  # An agent may put programs in a folder of the unit's PATH, and this runs
  # as root.
  scripts.secret = ''
    #!/bin/sh
    set -eu
    export PATH=/usr/sbin:/usr/bin:/sbin:/bin
    umask 077
    seed=$(mktemp -d)
    mount -o ro /dev/disk/by-label/CIDATA "$seed"
    trap 'umount "$seed"; rmdir "$seed"' EXIT
    sed -n 's/^#losos-t3-secret: //p' "$seed/user-data" >/run/losos-t3code/secret
    test -s /run/losos-t3code/secret
  '';

  # Not NoNewPrivileges, which would take sudo from the agents. A build that
  # runs out of memory takes its own process along, not the sessions beside
  # it (OOMPolicy). An agent deaf to SIGTERM may not use up the 80 seconds
  # the machine has to switch off.
  unit = ''
    [Unit]
    Description=Run agents for the T3 Code on the edge
    Wants=network-online.target
    Requires=opt-losos.mount
    After=network-online.target opt-losos.mount
    ConditionPathExists=/var/lib/t3os/done
    StartLimitIntervalSec=0

    [Service]
    WorkingDirectory=/home/coder
    RuntimeDirectory=losos-t3code
    RuntimeDirectoryMode=0700
    OOMPolicy=continue
    TimeoutStopSec=20
    Environment=PATH=${path}
    Environment=USER=coder LOGNAME=coder SHELL=/bin/bash HOME=/home/coder
    Environment=XDG_RUNTIME_DIR=/run/user/1000
    Environment=LOSOS_T3_USER=1000:1000
    Environment=LOSOS_T3_HOME=/home/coder
    Environment=LOSOS_T3_SECRET_FILE=/run/losos-t3code/secret
    Environment=LOSOS_T3_LISTEN=0.0.0.0:80
    ExecStartPre=/usr/local/lib/losos-t3code/secret
    ExecStart=/opt/losos/bin/losos-t3-worker
    SyslogIdentifier=losos-t3code
    StandardInput=null
    StandardOutput=journal+console
    StandardError=journal+console
    Restart=always
    RestartSec=10
    TimeoutStartSec=infinity

    [Install]
    WantedBy=multi-user.target
  '';
}
