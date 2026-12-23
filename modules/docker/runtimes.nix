# The runtimes a per-account Docker daemon offers (modules/docker.nix), each
# behind the front that gives a container its AppArmor profile (runtime.nix),
# and dockerd's flags that name them. dockerd keeps the name runc for its own
# unconfined one, hence losos-runc; nothing on the box asks for plain runc.
{ pkgs }:
let
  confined = import ./runtime.nix { inherit pkgs; };
  losos-runc = confined {
    name = "losos-runc";
    runtime = "${pkgs.docker.docker-runc}/bin/runc";
    profile = "losos-container";
  };
  krun = confined {
    name = "krun";
    runtime = "${crunAsKrun}/bin/krun";
    profile = "losos-container-vm";
    # The same crun by its own name: it keeps the state krun reads later.
    kvmOwner = {
      runtime = "${pkgs.crun}/bin/crun";
      profile = "losos-container";
    };
    inheritsOnExec = true;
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
