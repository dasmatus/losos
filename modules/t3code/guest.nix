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
      {
        path = "/etc/systemd/system/t3code.service";
        content = unit;
      }
    ];
    runcmd = [
      [
        "loginctl"
        "enable-linger"
        "coder"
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
        "t3code.service"
      ]
    ];
  }
)
