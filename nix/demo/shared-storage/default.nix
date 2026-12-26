# `nix run .#losos-demo`: the walk of demo.nix with its page in the browser.
# Everything it runs is in this package, so once built it needs no network.
{ pkgs }:
let
  walk = import ./demo.nix { inherit pkgs; };
in
pkgs.writeShellApplication {
  name = "losos-demo";
  runtimeInputs = [ pkgs.bun ];
  runtimeEnv.LOSOS_DEMO_DRIVER = "${walk.driver}/bin/nixos-test-driver";
  text = ''exec bun ${./show}/run.ts "$@"'';
}
