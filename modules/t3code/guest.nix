# The cloud-init document of a T3 Code machine (modules/t3code.nix), for
# Debian 13's cloud image. It holds no secret.
#
#   coder          uid 1000, sudo without a password and no way to log in
#                  with one. T3 Code installs itself as a service of this
#                  user, which lives on without a login (linger).
#   t3code.service runs `npx t3 connect` at every boot. The console shows
#                  what it says, and the box reads the sign-in code there.
#                  A code nobody used in ten minutes ends the command, and
#                  the next start brings a new one. Signed in, it finds its
#                  link and ends well at once.
#   /opt/losos     the box's disk of tools (tools.nix): Codex and OpenCode.
#   t3code-claude  downloads Claude Code at every boot, which also keeps it
#                  up to date. LosOS may not carry it: it is not free
#                  software. It starts once t3code.service has made sure of
#                  npm, and the sign-in does not wait for it.
#
# JSON is YAML, so the document needs no quoting of its own.
{ pkgs }:
let
  packages = [
    "nodejs"
    "npm"
    "git"
    "curl"
  ];

  # cloud-init installs the packages once. This makes up for a first boot
  # that was cut short or had no network.
  prepare = ''
    #!/bin/sh
    set -eu
    command -v npx >/dev/null && exit 0
    export DEBIAN_FRONTEND=noninteractive
    dpkg --configure -a
    apt-get update
    exec apt-get install --yes -o DPkg::Lock::Timeout=600 ${toString packages}
  '';

  # `t3 connect` also ends well when it could not install its service.
  connect = ''
    #!/bin/sh
    set -eu
    npx --yes t3 connect
    systemctl --user --quiet is-enabled t3code.service
    echo 'losos-t3code: connected'
  '';

  # The user's manager first: without it `t3 connect` installs no service.
  unit = ''
    [Unit]
    Description=Connect T3 Code
    Wants=network-online.target
    Requires=user@1000.service
    After=network-online.target user@1000.service
    StartLimitIntervalSec=0

    [Service]
    User=coder
    WorkingDirectory=~
    Environment=XDG_RUNTIME_DIR=/run/user/1000
    Environment=PATH=/home/coder/.local/bin:/usr/local/bin:/usr/bin:/bin
    ExecStartPre=+/usr/local/lib/losos-t3code/prepare
    ExecStart=/usr/local/lib/losos-t3code/connect
    SyslogIdentifier=losos-t3code
    StandardInput=null
    StandardOutput=journal+console
    StandardError=journal+console
    Restart=on-failure
    RestartSec=10
    TimeoutStartSec=infinity

    [Install]
    WantedBy=multi-user.target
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
    After=network-online.target t3code.service
    StartLimitIntervalSec=0

    [Service]
    Type=oneshot
    RemainAfterExit=yes
    User=coder
    WorkingDirectory=~
    ExecStart=/usr/bin/npm install --global --prefix /home/coder/.local @anthropic-ai/claude-code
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
        sudo = "ALL=(ALL) NOPASSWD:ALL";
      }
    ];
    package_update = true;
    inherit packages;
    write_files = [
      (script "/usr/local/lib/losos-t3code/prepare" prepare)
      (script "/usr/local/lib/losos-t3code/connect" connect)
      (file "/etc/systemd/system/opt-losos.mount" tools)
      (file "/etc/systemd/system/t3code.service" unit)
      (file "/etc/systemd/system/t3code-claude.service" claude)
    ];
    runcmd = [
      [
        "loginctl"
        "enable-linger"
        "coder"
      ]
      # On the path of every shell and service, after what `coder` installs.
      [
        "ln"
        "-sfn"
        "/opt/losos/bin/codex"
        "/opt/losos/bin/opencode"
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
