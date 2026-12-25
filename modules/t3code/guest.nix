# The cloud-init document of the T3 Code machine (modules/t3code.nix), for
# Debian 13's cloud image. It holds no secret: secret.nix adds that.
#
#   coder          uid 1000, whom the agents run as. No password and no sudo
#                  (worker.nix says why).
#   t3code.service the worker (worker.nix), which the edge's T3 Code asks to
#                  start agents.
#   /opt/losos     the box's disk of tools (tools.nix): Codex, OpenCode,
#                  Bun and the worker.
#   t3code-claude  downloads Claude Code at every boot, which also keeps it
#                  up to date. LosOS may not carry it: it is not free
#                  software. The worker does not wait for it.
#
# JSON is YAML, so the document needs no quoting of its own.
{ pkgs }:
let
  inherit (pkgs) lib;
  worker = import ./worker.nix;

  packages = [
    "git"
    "curl"
  ];

  # cloud-init installs the packages once. This makes up for a first boot
  # that was cut short or had no network.
  prepare = ''
    #!/bin/sh
    set -eu
    export PATH=/usr/sbin:/usr/bin:/sbin:/bin
    command -v git >/dev/null && command -v curl >/dev/null && exit 0
    export DEBIAN_FRONTEND=noninteractive
    dpkg --configure -a
    apt-get update
    exec apt-get install --yes -o DPkg::Lock::Timeout=600 ${toString packages}
  '';

  # The runner attaches it after the machine's own disk and the seed.
  tools = ''
    [Unit]
    Description=The agents LosOS brings
    Before=t3code.service

    [Mount]
    What=/dev/vdc
    Where=/opt/losos
    Type=squashfs
    Options=ro,nodev,nosuid

    [Install]
    WantedBy=multi-user.target
  '';

  claude = ''
    [Unit]
    Description=Download Claude Code
    Wants=network-online.target
    Requires=opt-losos.mount
    After=network-online.target opt-losos.mount
    StartLimitIntervalSec=0

    [Service]
    Type=oneshot
    RemainAfterExit=yes
    User=coder
    WorkingDirectory=~
    Environment=BUN_INSTALL=/home/coder/.local
    ExecStart=/opt/losos/bin/bun add --global --trust @anthropic-ai/claude-code
    Restart=on-failure
    RestartSec=60
    TimeoutStartSec=1800

    [Install]
    WantedBy=multi-user.target
  '';

  file = path: content: { inherit path content; };
  script = path: content: {
    inherit path content;
    permissions = "0755";
  };
in
pkgs.writeText "losos-t3code-user-data" (
  "#cloud-config\n"
  + builtins.toJSON {
    users = [
      {
        name = "coder";
        uid = 1000;
        shell = "/bin/bash";
        lock_passwd = true;
      }
    ];
    package_update = true;
    inherit packages;
    write_files = [
      (script "/usr/local/lib/losos-t3code/prepare" prepare)
    ]
    ++ lib.mapAttrsToList (name: script "/usr/local/lib/losos-t3code/${name}") worker.scripts
    ++ [
      (file "/etc/systemd/system/opt-losos.mount" tools)
      (file "/etc/systemd/system/t3code.service" worker.unit)
      (file "/etc/systemd/system/t3code-claude.service" claude)
    ];
    runcmd = [
      # On the path of every shell and service, after what `coder` installs.
      [
        "ln"
        "-sfn"
        "/opt/losos/bin/codex"
        "/opt/losos/bin/opencode"
        "/opt/losos/bin/bun"
        "/opt/losos/bin/bunx"
        "/opt/losos/bin/node"
        "/home/coder/.local/bin/claude"
        "/usr/local/bin/"
      ]
      [
        "systemctl"
        "daemon-reload"
      ]
      [
        "systemctl"
        "enable"
        "--now"
        "--no-block"
        "opt-losos.mount"
        "t3code.service"
        "t3code-claude.service"
      ]
    ];
  }
)
