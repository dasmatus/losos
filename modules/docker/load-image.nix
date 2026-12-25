# A unit that loads an image from the store into docker-mesh each time the
# daemon starts, so an upgrade of the box brings the next build. A service
# asked for before that is tried again until the image is there.
{ pkgs, image }:
let
  daemon = "losos-docker-mesh.service";
in
{
  # Wanted by the daemon, not at boot: when Docker's first start fails,
  # bindsTo ends this unit too, and only the daemon's next start brings it back.
  wantedBy = [ daemon ];
  after = [ daemon ];
  bindsTo = [ daemon ];
  environment.DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
  path = [
    pkgs.coreutils
    pkgs.docker-client
  ];
  script = ''
    ${import ./wait.nix pkgs}
    exec docker load --input ${image}
  '';
  serviceConfig = {
    Type = "oneshot";
    RemainAfterExit = true;
    Restart = "on-failure";
    RestartSec = 30;
    TimeoutStartSec = "15min";
    PrivateTmp = true;
    NoNewPrivileges = true;
  };
}
