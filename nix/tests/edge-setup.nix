# The first-time setup of an edge gateway (modules/edge-gateway-screen.nix,
# edge/registrar/src/server/manage/setup.rs): one machine with the gateway
# preset and the real page, whose host chose the setup code.
#
# 1. tty1 shows the page's address and the host's code, and not the manage key.
# 2. A wrong code makes no administrator.
# 3. The code makes the first one: the answer has the app to set up and the
#    manage key, and a code from that app signs in.
# 4. The setup is over: its file is gone, the code is refused, also after a
#    restart, and tty1 says who set the gateway up and shows the key.
# 5. With the last administrator removed it opens again.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-edge-setup";
  nodes.edge =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/edge.nix
        ../../modules/edge-gateway.nix
      ];
      _module.args.self.packages.x86_64-linux = {
        inherit (lososPkgs) losos-registrar losos-admin-ui;
      };
      networking.hostName = "edge";
      losos.edgeGateway.appliance.enable = true;
      environment.systemPackages = [ pkgs.curl ];
      # The framework gives root a password file, and raises the console log
      # level above the preset's, which would land on the pictures.
      users.users.root.hashedPasswordFile = lib.mkForce null;
      boot.consoleLogLevel = lib.mkForce 3;
      virtualisation = {
        memorySize = 1536;
        cores = 2;
        qemu.options = [
          "-smbios type=11,value=io.systemd.credential:losos.edge-setup-code=abcd2345"
        ];
      };
    };
  testScript = builtins.readFile ./edge-setup.py;
}
