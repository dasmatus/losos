# riverbox, the seller: in the edge's mesh, with the modules that let it hold
# storage it sold. Nothing here is told about the order.
{
  lososPkgs,
  token,
}:
{ nodes, pkgs, ... }:
let
  edge = nodes.edge.networking.primaryIPAddress;
  tokenFile = "/var/secrets/losos-proxy-token";
in
{
  imports = [
    ../../../modules/options.nix
    ../../../modules/credentials.nix
    ../../../modules/hivemind.nix
    ../../../modules/cluster.nix
    ../../../modules/proxy.nix
  ];
  systemd.tmpfiles.rules = [
    "d /var/secrets 0700 root root - -"
    "f ${tokenFile} 0600 root root - ${token}"
  ];
  time.timeZone = "Europe/Berlin";
  # As modules/hardening.nix has it on every box: containers are confined.
  security.apparmor.enable = true;
  lososInternal.storageImage = lososPkgs.losos-image-rest-server;
  losos = {
    hostName = "riverbox";
    tpm.enable = false;
    sharingMyStorage = true;
    docker.enable = true;
    docker.volumes.package = lososPkgs.losos-volumes;
    hivemind.package = lososPkgs.losos-hivemind;
    cluster.enable = true;
    cluster.serverAddr = "${edge}:2377";
    edgeGateway = {
      tunnel.enable = true;
      tunnelEndpoint = "${edge}:2333";
      registrarUrl = "http://${edge}:8443";
      hostname = "riverbox.losos.cfd";
      applianceId = "riverbox";
      inherit tokenFile;
      registrar.package = lososPkgs.losos-registrar;
    };
  };
  environment.systemPackages = [
    pkgs.curl
    pkgs.jq
  ];
}
