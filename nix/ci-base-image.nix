# The image Mesh CI's jobs run in unless they name one (modules/ci.nix): the
# tools a workflow expects of ubuntu-latest that matter most, small enough
# for a 4 GiB box. JavaScript actions run with the host's node through
# /nix/store, so node is not in here. The tag is dockerTools' hash of the
# contents, so a new build is a new name and is loaded again: the pm plugin
# (nix/ci-pm-plugin.nix) loads it before a job's containers start, unless
# Podman has it.
#
# Nix is in it, with its database, so `nix build` works in a job and the
# `losos/nix-build` step (backend/src/ci/runner/job/nix_build.rs) can turn a
# flake output into an artifact. Rootless Podman runs the job as root of
# its own user namespace, so Nix is single-user: no daemon, no build users,
# no sandbox inside the container that already is one.
#
# A job mounts the box's /nix/store over the image's, and the image's /bin and
# /etc are links into the store. So the box needs these `contents` in its own
# store too: modules/ci.nix takes them from here.
{ pkgs }:

let
  nixConf = pkgs.writeTextDir "etc/nix/nix.conf" ''
    experimental-features = nix-command flakes
    build-users-group =
    sandbox = false
    max-jobs = auto
  '';
  contents = with pkgs; [
    bashInteractive
    coreutils
    findutils
    diffutils
    gnugrep
    gnused
    gawk
    gnutar
    gzip
    xz
    zstd
    unzip
    which
    procps
    gnumake
    jq
    git
    curl
    cacert
    python3Minimal
    nix
    nixConf
    dockerTools.usrBinEnv
    dockerTools.binSh
    dockerTools.caCertificates
    dockerTools.fakeNss
  ];
in
(pkgs.dockerTools.buildLayeredImageWithNixDb {
  name = "losos-ci-base";
  inherit contents;
  extraCommands = ''
    mkdir -p tmp root
    chmod 1777 tmp
  '';
  config = {
    Env = [
      "PATH=/usr/local/bin:/usr/bin:/bin"
      "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
      "GIT_SSL_CAINFO=/etc/ssl/certs/ca-bundle.crt"
      "LANG=C.UTF-8"
      "NIX_SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"
      "NIX_PAGER=cat"
      "USER=root"
      "HOME=/root"
    ];
    WorkingDir = "/github/workspace";
  };
}).overrideAttrs (old: {
  passthru = old.passthru // {
    inherit contents;
  };
})
