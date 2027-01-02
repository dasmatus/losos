# The machine that stands in for the internet in nix/tests/repair.nix. Its
# address is a public one, so the container's firewall is tested as it is.
{ pkgs }:

let
  inherit (pkgs) lib;
  hosts = [
    "opencode.ai"
    "registry-1.docker.io"
    "auth.docker.io"
    "ghcr.io"
    "hub.docker.com"
    "raw.githubusercontent.com"
  ];
  tls = pkgs.runCommand "repair-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=repair test" \
      -addext "subjectAltName=${lib.concatMapStringsSep "," (host: "DNS:${host}") hosts}" \
      -keyout $out/key.pem -out $out/cert.pem
  '';
in
rec {
  address = "198.51.100.1";
  kept = "/var/lib/internet/asked.jsonl";
  extraHosts = "${address} ${toString hosts}";
  certificate = "${tls}/cert.pem";

  machine = _: {
    virtualisation.vlans = [ 1 ];
    networking.firewall.allowedTCPPorts = [ 443 ];
    networking.interfaces.eth1.ipv4.addresses = [
      {
        inherit address;
        prefixLength = 24;
      }
    ];
    systemd.services.internet = {
      wantedBy = [ "multi-user.target" ];
      serviceConfig = {
        StateDirectory = "internet";
        ExecStart = "${pkgs.python3}/bin/python3 -I ${./server.py} ${tls}/cert.pem ${tls}/key.pem ${kept}";
      };
    };
  };
}
