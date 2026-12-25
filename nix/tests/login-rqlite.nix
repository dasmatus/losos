# nixos-test-vms config for the password and TLS around LosOS Login's
# rqlite (modules/login-rqlite.nix).
#
# Two boxes whose rqlite nodes are a cluster, each told of the other's
# certificate, and a stranger on the same LAN who has the password but no
# certificate either box knows. It checks that a sign-in on one box holds on
# the other, that a program without the password and a node without a known
# certificate are turned away, that the secrets stay out of reach, and that
# rqlite does not start without them. A last box updates from a system whose
# rqlite had no password (login-rqlite-older.nix).
#
# A cluster needs one password and certificates known in advance, so the
# test seals its own values before the box would make them.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  twice = text: text + text;
  hex = digits: twice (twice (twice digits)); # 8 digits to 32 bytes
  password = hex "0badcafe";
  keys = {
    one = hex "11111111";
    two = hex "22222222";
    stranger = hex "33333333";
  };

  # What login-rqlite.sh makes of a key, before any box has booted.
  made =
    name:
    pkgs.runCommand "rqlite-files-${name}" { nativeBuildInputs = [ pkgs.openssl ]; } ''
      mkdir credentials $out
      printf %s ${password} > credentials/rqlite-password
      printf %s ${keys.${name}} > credentials/rqlite-tls-key
      NODE_ID=${name} STATE_DIRECTORY=$PWD CREDENTIALS_DIRECTORY=$PWD/credentials \
        RUNTIME_DIRECTORY=$out PEER_CERTIFICATES= \
        CERTIFICATE_CONFIG=${../../modules/login-rqlite.cnf} \
        bash -euo pipefail ${../../modules/login-rqlite.sh}
      grep -v -e ----- $out/cert.pem | tr -d '\n' > $out/line
      chmod 0644 $out/*
    '';

  box =
    {
      name,
      peer,
      address,
      join,
    }:
    { config, lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
      ];
      losos = {
        hostName = "box-${name}";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = lososPkgs.losos-admin-ui;
        git.enable = false;
        identity.rqlite = {
          nodeId = name;
          advertiseAddr = address;
          peerCertificates = [ (builtins.readFile "${made peer}/line") ];
          inherit join;
        };
      };
      environment.systemPackages = [ pkgs.openssl ];
      systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
      systemd.services.test-rqlite-credentials = {
        description = "Seal the test's rqlite password and key";
        requiredBy = [ "losos-credentials.service" ];
        before = [ "losos-credentials.service" ];
        after = [ "local-fs.target" ];
        path = [ config.systemd.package ];
        serviceConfig.Type = "oneshot";
        script = ''
          mkdir -p -m 0700 /etc/credstore.encrypted
          seal() {
            printf %s "$2" | systemd-creds --with-key=host --name="$1" encrypt - "/etc/credstore.encrypted/$1"
          }
          seal rqlite-password ${password}
          seal rqlite-tls-key ${keys.${name}}
        '';
      };
      virtualisation = {
        memorySize = 1536;
        cores = 2;
        vlans = [ 1 ];
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-login-rqlite";

  nodes = {
    one = box {
      name = "one";
      peer = "two";
      address = "192.168.1.1";
      join = [ ];
    };
    stranger = {
      environment.systemPackages = [
        pkgs.curl
        pkgs.openssl
        pkgs.rqlite
      ];
      environment.etc."rqlite".source = made "stranger";
      virtualisation.vlans = [ 1 ];
    };
    two = box {
      name = "two";
      peer = "one";
      address = "192.168.1.3";
      join = [ "192.168.1.1:4002" ];
    };
    updated = import ./login-rqlite-older.nix {
      inherit pkgs lososPkgs;
      peer = builtins.readFile "${made "one"}/line";
    };
  };

  testScript = ''
    PASSWORD = "${password}"
    ONE_CERT = "${made "one"}/cert.pem"
  ''
  + builtins.readFile ./login-rqlite.py;
}
