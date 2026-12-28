# Backups on storage bought on the mesh: encrypted on the owner's box, and
# nothing but ciphertext on the edge or on the box that sold the room.
#
# Three VMs, all with the published modules (mesh-backup/):
#
#   * `edge` has the Swarm, the tunnels and the market (USDC on a test
#     network whose chain is never reached), and a ledger with one paid
#     storage order;
#   * `seller` is riverbox, which joins that Swarm and sold the storage;
#   * `buyer` is mattbox, which bought it and keeps its backups there.
#
# What is asserted:
#
#   1. the edge makes the order's server on the seller's box: beside a volume
#      of the size bought, as nobody, reached only through the tunnel, and
#      refusing anyone without the edge's password;
#   2. choosing the order keeps no secret on the buyer's box: the sealed
#      target names the repository and the order, and the door's key is made
#      from the recovery code on every run;
#   3. no official edge is in reach of a VM (official means a TPM-attested
#      gateway), so lososd keeps the choice and says the door is not keyed.
#      The test keys it as lososd's relay would, with the box's tenant token
#      and a key it derives with sha256sum, not with lososd's code;
#   4. the door refuses a wrong key and a path that is not restic's;
#   5. a backup through lososd reaches the volume, and neither the seller's
#      disk nor the edge's own hop to the tunnel carries a sentence from the
#      owner's files, while the buyer's box does (the positive control);
#   6. a door keyed to another code turns a backup away in plain words;
#   7. the recovery code brings the files back from the bought volume;
#   8. when the month is over the server goes and the door is shut, the
#      buyer's volume stays, and the seller's room is free again once the
#      operator removes the service.
{ pkgs, common }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  order = "ord_0a1b2c3d4e5f60718293a4b5";
  edgeUrl = "https://edge:9443";
  token = "test-proxy-token-0123456789abcdef";

  # A CA the box trusts and a certificate for the edge's name. The store
  # keeps the fixture while its inputs stay the same, so it is valid for
  # ten years rather than days after the first build.
  tls = pkgs.runCommand "losos-mesh-backup-tls" { nativeBuildInputs = [ pkgs.openssl ]; } ''
    mkdir -p $out
    openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -subj "/CN=test CA" \
      -keyout $out/ca.key -out $out/ca.pem
    openssl req -newkey rsa:2048 -nodes -subj "/CN=edge" -keyout $out/tls.key -out tls.csr
    printf 'subjectAltName=DNS:edge\n' > ext
    openssl x509 -req -in tls.csr -CA $out/ca.pem -CAkey $out/ca.key \
      -CAcreateserial -days 3650 -extfile ext -out $out/tls.pem
  '';

  # pasta copies the default route's interface into the daemon's namespace:
  # make that the LAN, as on a real box.
  onLan = {
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
    };
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      diskSize = 4096;
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-mesh-backup";

  nodes.edge.imports = [
    onLan
    (import ./mesh-backup/edge.nix {
      inherit
        lososPkgs
        order
        token
        tls
        ;
    })
  ];
  nodes.seller.imports = [
    onLan
    (import ./mesh-backup/seller.nix { inherit lososPkgs token; })
  ];
  nodes.buyer = import ./mesh-backup/buyer.nix {
    inherit
      common
      lososPkgs
      edgeUrl
      token
      tls
      ;
  };

  testScript = ''
    ORDER = "${order}"
    EDGE = "${edgeUrl}"
    TOKEN = "${token}"
  ''
  + builtins.readFile ./mesh-backup/helpers.py
  + builtins.readFile ./mesh-backup/test.py;
}
