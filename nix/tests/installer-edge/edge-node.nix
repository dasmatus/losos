# The edge of ../installer-edge.nix: a registrar that serves Tang keys on
# `port`, and DHCP for the machines it boots beside.
{ lososPkgs, port }:
{ lib, pkgs, ... }:
{
  environment.etc."losos-test/tenants.json".text = "{}";
  systemd.tmpfiles.rules = [ "d /var/lib/reg 0700 root root -" ];
  # The registrar as modules/edge.nix starts it with losos.edgeGateway.tang,
  # stripped of what this test does not need (edge-unlock.nix).
  systemd.services.registrar = {
    wantedBy = [ "multi-user.target" ];
    after = [ "systemd-tmpfiles-setup.service" ];
    environment.RUST_LOG = "info";
    serviceConfig.ExecStart = lib.escapeShellArgs [
      "${lososPkgs.losos-registrar}/bin/losos-registrar"
      "serve"
      "--listen"
      "0.0.0.0:${toString port}"
      "--port-range"
      "20000-20010"
      "--registry"
      "/var/lib/reg/registry.json"
      "--traefik-provider-listen"
      "127.0.0.1:8090"
      "--tunnel-config"
      "/var/lib/reg/tunnel.json"
      "--tenants-file"
      "/etc/losos-test/tenants.json"
      "--tang-dir"
      "/var/lib/reg/tang"
      "--tangd"
      "${pkgs.tang}/libexec/tangd"
      "--tangd-keygen"
      "${pkgs.tang}/libexec/tangd-keygen"
    ];
  };
  services.dnsmasq = {
    enable = true;
    settings = {
      interface = "eth1";
      bind-interfaces = true;
      port = 0;
      dhcp-range = [ "192.168.1.100,192.168.1.200,255.255.255.0,1h" ];
    };
  };
  networking.firewall.allowedTCPPorts = [ port ];
  networking.firewall.allowedUDPPorts = [ 67 ];
  environment.systemPackages = [ pkgs.curl ];
}
