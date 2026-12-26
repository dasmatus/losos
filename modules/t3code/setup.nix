# How the T3 Code machine becomes a t3os (t3os.nix), once, at its first
# boot: LosOS copies t3os's files over the machine's own, and then t3os's
# first boot installs its packages and tools and restarts the machine.
#
# t3os leaves a stamp for every step it has done, and skips those it finds.
# LosOS stamps the ones that do not fit here beforehand:
#
#   storage         splits a PC's disk. The machine gets a swap file.
#   tailscale_join  nothing but the edge's tunnel leads here.
#   t3code          T3 Code runs on the edge.
#   claude, codex   LosOS brings or downloads them (guest.nix, tools.nix).
{
  # Any part may be cut short, and is then done again.
  script = ''
    #!/bin/sh
    set -eu
    export PATH=/usr/sbin:/usr/bin:/sbin:/bin
    state=/var/lib/t3os
    [ ! -e $state/losos ] || exit 0

    # As much as t3os gives a PC with a small disk: an eighth of it.
    if ! grep -q '^/swapfile ' /etc/fstab; then
      size=$(df --output=size --block-size=M / | tail -n 1 | tr -dc 0-9)
      rm -f /swapfile
      fallocate -l "$((size / 8))M" /swapfile
      chmod 0600 /swapfile
      mkswap /swapfile
      echo '/swapfile none swap sw 0 0' >>/etc/fstab
    fi
    swapon -a

    chattr -a $state/history.jsonl 2>/dev/null || true
    cp -R /opt/losos/t3os/. /
    for step in storage tailscale_join claude codex t3code; do
      touch "$state/$step.done"
    done
    # As t3os does: the usual /tmp is in memory, and agents fill it.
    systemctl mask ssh.service ssh.socket tmp.mount
    systemctl daemon-reload
    systemctl enable t3os-firstboot.service t3os-firewall.service chrony-wait.service
    sync
    touch $state/losos
    systemctl start --no-block t3os-firstboot.service
  '';

  unit = ''
    [Unit]
    Description=Make this machine a t3os
    Requires=opt-losos.mount
    After=opt-losos.mount
    ConditionPathExists=!/var/lib/t3os/losos
    StartLimitIntervalSec=0

    [Service]
    Type=oneshot
    ExecStart=/usr/local/lib/losos-t3code/setup
    Restart=on-failure
    RestartSec=20

    [Install]
    WantedBy=multi-user.target
  '';
}
