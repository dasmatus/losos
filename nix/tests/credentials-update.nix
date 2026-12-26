# An update that brings a new secret: losos-credentials has to run again, or
# the service that reads the secret never starts. A sign-in path starts the
# old reader once more while the update stops it, as v0.8.0's did.
{ pkgs }:
let
  running = "${pkgs.coreutils}/bin/sleep infinity";
in
pkgs.testers.nixosTest {
  name = "losos-credentials-update";

  nodes.box =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ./patient.nix
      ];
      losos.tpm.enable = false;
      losos.credentials.entries =
        lib.mapAttrs
          (name: services: {
            inherit services;
            app = "Test";
            description = "The ${name} secret";
            format = "hex-32";
          })
          {
            old = [
              "reader"
              "slow-reader"
            ];
            new = [ "new-reader" ];
          };
      systemd.paths.reader = {
        wantedBy = [ "multi-user.target" ];
        pathConfig.PathExists = "/etc/hostname";
      };
      systemd.services = {
        reader.serviceConfig.ExecStart = running;
        slow-reader = {
          wantedBy = [ "multi-user.target" ];
          serviceConfig.ExecStart = running;
        };
        new-reader = {
          wantedBy = [ "multi-user.target" ];
          script = ''
            test -s "$CREDENTIALS_DIRECTORY/new"
            exec ${running}
          '';
        };
      };
      specialisation.older.configuration = {
        losos.credentials.entries.new = {
          services = lib.mkForce [ ];
          format = lib.mkForce null;
        };
        systemd.services = {
          new-reader.enable = false;
          # Down after every stop is queued, then started by its path again.
          reader.serviceConfig.ExecStop = "${pkgs.coreutils}/bin/sleep 10";
          # Its stop holds back the stop of losos-credentials meanwhile.
          slow-reader.serviceConfig.ExecStop = "${pkgs.coreutils}/bin/sleep 40";
        };
      };
    };

  testScript = ''
    box.start()
    box.wait_for_unit("multi-user.target", timeout=900)
    system = box.succeed("readlink -f /run/current-system").strip()

    with subtest("an older build runs without the secret"):
        box.succeed(f"{system}/specialisation/older/bin/switch-to-configuration test")
        box.succeed("rm /etc/credstore.encrypted/new")
        box.wait_for_unit("reader.service")
        box.wait_for_unit("slow-reader.service")

    with subtest("the update makes the secret and its reader starts"):
        box.succeed(f"{system}/bin/switch-to-configuration test")
        box.succeed("test -s /etc/credstore.encrypted/new")
        box.wait_for_unit("new-reader.service", timeout=60)
  '';
}
