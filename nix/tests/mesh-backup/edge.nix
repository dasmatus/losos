# The edge, with the published modules: its Swarm and the market on, and a
# ledger that holds one paid storage order of mattbox's nobody has made yet.
{
  lososPkgs,
  order,
  token,
  tls,
}:
{ config, pkgs, ... }:
let
  tokenFile = "/var/secrets/losos-proxy-token";
  ledger = pkgs.writeText "market-test.json" (
    builtins.toJSON {
      mode = "test";
      orders.${order} = {
        id = order;
        listing_id = "lst_0a1b2c3d4e5f6071";
        buyer = "mattbox";
        seller = "riverbox";
        kind = "storage";
        quantity = 1;
        unit_price = 100;
        amount = 100;
        fee = 4;
        currency = "usd";
        status = "paid";
        created_at = 1760000000;
        paid_at = 1760000100;
        expires_at = 4102444800;
      };
    }
  );
  box = name: {
    hostname = "${name}.losos.cfd";
    inherit tokenFile;
    cluster = true;
    market = true;
  };
in
{
  imports = [
    ../../../modules/options.nix
    ../../../modules/edge.nix
  ];
  _module.args.self.packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;

  losos.edgeGateway = {
    enable = true;
    acmeEmail = "test@losos.cfd";
    registrarApiBind = "0.0.0.0";
    registrarApiPort = 8443;
    cluster.enable = true;
    cluster.advertiseAddr = config.networking.primaryIPAddress;
    tenants.riverbox = box "riverbox";
    tenants.mattbox = box "mattbox";
    market = {
      enable = true;
      # A test network, so the market is in test mode. Its RPC URL points at
      # a closed port: nothing here reads the chain.
      usdc = {
        enable = true;
        networks.base-sepolia = {
          pay = "0x5fbdb2315678afecb367f032d93f642f64180aa3";
          treasury = "0x9965507d1a55bcc2695c58ba16fb37d819b0a4dc";
          rpcUrlSealed = "/var/secrets/rpc.cred";
        };
        releaserKeySealed = "/var/secrets/releaser.cred";
      };
    };
  };

  systemd.tmpfiles.rules = [
    "d /var/secrets 0700 root root - -"
    "f ${tokenFile} 0600 root root - ${token}"
    "d /var/lib/losos-registrar 0700 root root - -"
    "C /var/lib/losos-registrar/market-test.json 0600 root root - ${ledger}"
  ];

  # As an operator would seal them. The key is anvil's second default one.
  systemd.services.seal-usdc-fixtures = {
    before = [ "losos-registrar.service" ];
    requiredBy = [ "losos-registrar.service" ];
    after = [ "systemd-tmpfiles-setup.service" ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    script = ''
      printf %s http://127.0.0.1:9 \
        | systemd-creds encrypt --name=usdc-rpc-base-sepolia - /var/secrets/rpc.cred
      printf %s 59c6995e998f97a5a0044966f0945389dc9e86dae88c7a8412f4603b6b78690d \
        | systemd-creds encrypt --name=usdc-releaser-key - /var/secrets/releaser.cred
    '';
  };

  # A certificate the buyer's box trusts, in front of the edge's Traefik:
  # there is no certificate authority to ask in here. What Traefik does with
  # a restic pack is part of the test.
  services.nginx = {
    enable = true;
    clientMaxBodySize = "80m";
    virtualHosts.edge = {
      onlySSL = true;
      listen = [
        {
          addr = "0.0.0.0";
          port = 9443;
          ssl = true;
        }
      ];
      sslCertificate = "${tls}/tls.pem";
      sslCertificateKey = "${tls}/tls.key";
      locations."/" = {
        proxyPass = "https://127.0.0.1:443";
        extraConfig = ''
          proxy_ssl_server_name on;
          proxy_ssl_name register.losos.cfd;
          proxy_set_header Host register.losos.cfd;
        '';
      };
    };
  };
  networking.firewall.allowedTCPPorts = [ 9443 ];

  environment.systemPackages = [
    pkgs.curl
    pkgs.jq
    pkgs.tcpdump
  ];
}
