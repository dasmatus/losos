# t3os (https://github.com/pingdotgg/t3os, MIT), the setup of an Ubuntu for
# coding agents, as the folder a T3 Code machine copies over its own root
# (setup.nix). It is what t3os's `stick/build.sh` and `late.sh` put on a PC,
# without the parts for real hardware:
#
#   kernel      t3os takes a newer one from the next Ubuntu for new Wi-Fi
#               cards. Here it stays Ubuntu's own for virtual machines.
#   SSH, Wi-Fi  the machine has neither.
#
# What LosOS adds is in ./t3os/. To move to a newer release, change the
# version and the hash; every --replace-fail then says whether it still fits.
{ pkgs }:
let
  version = "0.0.4";
  source = pkgs.fetchurl {
    url = "https://github.com/pingdotgg/t3os/releases/download/v${version}/t3os.tar.gz";
    hash = "sha256-QGkFyunhXzZzci7FexjK3Ld2SRxLcqBgimdQoflkMNk=";
  };

  # What the first boot reads. No ping to T3's makers after the setup.
  settings = pkgs.writeText "t3os-settings" ''
    T3OS_USER=coder
    T3OS_HOSTNAME=t3code
    T3OS_HOSTNAME_PREFIX=t3code
    T3CODE_CHANNEL=stable
    T3OS_INSTALL_PING=0
    T3OS_LOCK_PASSWORD=1
  '';

  # The first line of the machine's t3os history, which `t3os info` reads.
  # Its first boot puts in the time.
  history = pkgs.writeText "t3os-history" (
    builtins.toJSON {
      time = "1970-01-01T00:00:00Z";
      kind = "install";
      inherit version;
      stage = "alpha";
      commit = "dcbf1566c10c0ebd4874b773055e65405cc8fd53";
      modified = true;
      build = "losos";
      by = "losos";
    }
    + "\n"
  );
in
pkgs.runCommand "losos-t3os-${version}" { } ''
  tar -xzf ${source}
  cd t3os
  grep -qx version=${version} VERSION
  root=stick/root
  share=$root/usr/local/share/t3os

  rm -r $root/etc/ssh $root/etc/networkd-dispatcher $root/etc/modprobe.d
  rm $root/etc/apt/{sources.list.d,preferences.d}/t3os-kernel* \
    $root/etc/apt/apt.conf.d/52t3os-kernel \
    $root/usr/local/sbin/t3os-wifi $root/etc/systemd/system/t3os-wifi.service
  substituteInPlace $root/usr/local/lib/t3os/packages.sh --replace-fail \
    kernel_package=linux-image-generic-hwe-26.04-edge kernel_package=linux-image-virtual
  # Its steps are skipped by name (setup.nix), and one that is gone would run.
  for step in storage tailscale_join claude codex t3code; do
    grep -Eq "^(try_)?step $step " $root/usr/local/sbin/t3os-firstboot
  done

  install -D -m 0644 ${settings} $root/etc/t3os/settings
  install -D -m 0644 ${history} $root/var/lib/t3os/history.jsonl
  echo losos >$root/etc/t3os/build-id
  install -m 0755 stick/install-linux-user.sh $share/
  install -m 0755 bin/t3os-doctor $root/usr/local/bin/
  install -m 0644 LICENSE $share/
  install -D -m 0644 -t $share/guide README.md UPDATING.md VERSION
  install -D -m 0644 -t $share/guide/docs docs/guide.txt docs/security.md

  cp -R ${./t3os}/root/. $root/
  chmod -R u+w $root
  cat ${./t3os/agents.md} >>$root/etc/t3os/AGENTS.md
  install -D -m 0644 $root/etc/t3os/AGENTS.md $share/guide/stick/root/etc/t3os/AGENTS.md

  chmod -R u=rwX,go=rX $root
  chmod 0755 $root/usr/local/{bin,sbin}/* \
    $root/usr/local/lib/t3os/{release,console,panel} $root/usr/local/lib/losos-t3code/{screen-password,agents/*,last/*} \
    $root/etc/update-motd.d/01-t3os
  cp -R $root $out
''
