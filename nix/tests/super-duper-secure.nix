# The mode on a booted box beside a SimpleX relay, Tor off: the key is a
# sealed credential and the database not plain SQLite, two people invite,
# talk and share a group, the relay and disk keep no message text, only
# root and the service open the API, and the spare key alone is refused.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  relay = import ./super-duper-secure/relay.nix {
    inherit pkgs;
    inherit (pkgs) lib;
  };
in
pkgs.testers.nixosTest {
  name = "losos-super-duper-secure";

  nodes = {
    relay = relay.node;
    # The pages are not opened here; the API is called directly.
    box = import ./super-duper-secure/box.nix {
      inherit pkgs lososPkgs relay;
      ui = pkgs.writeTextDir "index.html" "<!doctype html>";
    };
  };

  testScript =
    builtins.readFile ./super-duper-secure/script.py
    + builtins.readFile ./super-duper-secure/no-plaintext.py;
}
