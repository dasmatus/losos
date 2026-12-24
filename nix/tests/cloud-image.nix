# nixos-test for starting a rented machine from an image in LosOS Cloud
# (POST /api/vms/images/cloud, backend/src/http/vm_image_copy.rs).
#
# Three VMs on one network:
#   * `edge`:   an open gateway the box trusts (nix/tests/open-gateway.nix)
#               that sells machines, its registrar behind TLS on :8444;
#   * `box`:    LosOS Cloud, lososd, the front vhost and LosOS Login, on a
#               box that shares its disk;
#   * `laptop`: curl and a browser (nix/tests/screens).
#
# cloud-image.py says what it asserts. The market needs the mesh, which this
# test does not exercise (nix/tests/market-vm.nix says why): nothing is
# bought and no machine starts. `before`, a path to an earlier
# admin-ui/app, builds that UI instead and takes the Before picture alone.
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  openGateway = import ./open-gateway.nix { inherit pkgs lososPkgs; };
  ui = import ./admin-ui-without-lab.nix (
    lososPkgs.losos-admin-ui.overrideAttrs (_: lib.optionalAttrs (before != null) { src = before; })
  );
  edgeName = "edge.losos.dasmat.us";
  registrarUrl = "https://${edgeName}:8444";
  proxyToken = "/var/secrets/losos-proxy-token";
  agentToken = "/var/secrets/losos-mesh-agent-token";
  secrets = [
    "d /var/secrets 0700 root root - -"
    "f ${proxyToken} 0600 root root - test-proxy-token-0123456789abcdef"
    "f ${agentToken} 0600 root root - test-agent-token"
  ];

  # The edge's TLS, and the image: 40 MiB that do not compress, in a disk of
  # 1 GiB.
  fixture =
    pkgs.runCommand "losos-cloud-image-fixture"
      {
        nativeBuildInputs = [
          pkgs.openssl
          pkgs.qemu-utils
        ];
      }
      ''
        mkdir -p $out
        openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=test CA" \
          -addext "basicConstraints=critical,CA:TRUE" -keyout ca.key -out $out/ca.pem
        openssl req -newkey rsa:2048 -nodes -subj "/CN=${edgeName}" \
          -keyout $out/tls.key -out tls.csr
        printf 'subjectAltName=DNS:${edgeName}\n' > ext
        openssl x509 -req -in tls.csr -CA $out/ca.pem -CAkey ca.key \
          -CAcreateserial -days 3650 -extfile ext -out $out/tls.pem
        head -c 40M /dev/urandom > disk.raw
        truncate -s 1G disk.raw
        qemu-img convert -f raw -O qcow2 disk.raw $out/router.qcow2
      '';
in

pkgs.testers.nixosTest {
  name = "losos-cloud-image${lib.optionalString (before != null) "-before"}";

  nodes = {
    edge = _: {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        ../../modules/edge-credentials.nix
        ../../modules/edge-vms.nix
        (openGateway.edge registrarUrl)
      ];
      _module.args.self.packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      systemd.tmpfiles.rules = secrets;
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.dasmat.us";
        publicDomain = "losos.dasmat.us";
        tenants.mattbox = {
          hostname = "mattbox.boxes.losos.dasmat.us";
          tokenFile = proxyToken;
          market = true;
        };
        cluster = {
          enable = true;
          advertiseAddr = "192.0.2.1";
          agentTokenFile = agentToken;
        };
        market = {
          enable = true;
          currency = "usd";
          usdc = {
            enable = true;
            networks.base = {
              pay = "0x00000000000000000000000000000000000000aa";
              treasury = "0x00000000000000000000000000000000000000bb";
            };
          };
        };
        vms.enable = true;
      };
      services.nginx = {
        enable = true;
        virtualHosts.${edgeName} = {
          listen = [
            {
              addr = "0.0.0.0";
              port = 8444;
              ssl = true;
            }
          ];
          onlySSL = true;
          sslCertificate = "${fixture}/tls.pem";
          sslCertificateKey = "${fixture}/tls.key";
          locations."/" = {
            proxyPass = "http://127.0.0.1:8443";
            extraConfig = ''
              client_max_body_size 0;
              proxy_request_buffering off;
            '';
          };
        };
      };
      networking.firewall.allowedTCPPorts = [ 8444 ];
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };

    box =
      { nodes, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
          ../../modules/cloud.nix
          openGateway.box
        ];
        networking.hostName = "mattbox";
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          cloud.enable = true;
          cloud.photos.faces = false;
          git.enable = false;
          edgeGateway = {
            tunnel.enable = true;
            inherit registrarUrl;
          };
        };
        systemd.tmpfiles.rules = secrets;
        security.pki.certificateFiles = [ "${fixture}/ca.pem" ];
        networking.hosts.${nodes.edge.networking.primaryIPAddress} = [ edgeName ];
        environment.systemPackages = [ pkgs.jq ];
        virtualisation = {
          memorySize = 3072;
          cores = 2;
          diskSize = 4096;
        };
      };

    laptop =
      { nodes, ... }:
      {
        imports = [ screens.browser ];
        networking.hosts.${nodes.box.networking.primaryIPAddress} = [ "mattbox.local" ];
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        environment.etc."router.qcow2".source = "${fixture}/router.qcow2";
      };
  };

  testScript =
    openGateway.script
    + "BEFORE = ${if before == null then "False" else "True"}\n"
    + builtins.readFile ./cloud-image.py;
}
