# The runtimes a per-account Docker daemon offers (modules/docker.nix), each
# behind the front that gives a container its AppArmor profile (runtime.nix),
# and dockerd's flags that name them. dockerd keeps the name runc for its own
# unconfined one, hence losos-runc; nothing on the box asks for plain runc.
{ pkgs }:
let
  confined = import ./runtime.nix { inherit pkgs; };
  runc = {
    runtime = "${pkgs.docker.docker-runc}/bin/runc";
    profile = "losos-container";
  };
  plugins = runc // {
    profile = "losos-docker-plugin";
  };
  losos-runc = confined (
    runc
    // {
      name = "losos-runc";
      inherit plugins;
    }
  );
  krun = confined {
    name = "krun";
    runtime = "${crunAsKrun}/bin/krun";
    profile = "losos-container-vm";
    # runc, not crun: `crun exec` writes to the container's cgroup itself, and
    # only the user's systemd may (user-manager.nix). runc asks it to.
    kvmOwner = runc;
    manyFiles = true;
    inherit plugins;
  };
  # crun picks its krun handler from the name it is called by.
  crunAsKrun = pkgs.runCommand "losos-krun" { } ''
    mkdir -p $out/bin
    ln -s ${pkgs.crun}/bin/crun $out/bin/krun
  '';
in
[
  "--add-runtime"
  "krun=${krun}/bin/krun"
  "--add-runtime"
  "losos-runc=${losos-runc}/bin/losos-runc"
]
