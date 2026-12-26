# nixos-test-vms config for modules/login-import.nix: an authenticator app
# from Authelia's database, which root copies and LosOS Login's user reads.
#
# The box's own app is sealed into a database as Authelia kept it, and rqlite
# is wiped. The app must then be asked for again, the database must be as it
# was and the copy gone. The steps are nix/tests/login-import.py.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  # The admin pages themselves are not under test; one file stands in.
  stubUi = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out
    echo "admin ui" > $out/index.html
  '';
in
pkgs.testers.nixosTest {
  name = "losos-login-import";
  nodes = {
    box =
      { lib, ... }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
        ];
        losos = {
          hostName = "mattbox";
          backend.package = lososPkgs.losos-ctl;
          admin.ui = stubUi;
          git.enable = false;
        };
        # Box.start switches to the box's own system.
        system.switch.enable = true;
        systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
        environment.systemPackages = [
          pkgs.jq
          (pkgs.python3.withPackages (python: [ python.cryptography ]))
        ];
        # nixpkgs cannot build Python's own manual, which comes with it.
        documentation.doc.enable = false;
        environment.etc."make-authelia.py".source = ./login-import-database.py;
        virtualisation = {
          memorySize = 1536;
          cores = 2;
        };
      };
    laptop.environment.systemPackages = [ pkgs.curl ];
  };
  testScript = builtins.readFile ./login-box.py + builtins.readFile ./login-import.py;
}
