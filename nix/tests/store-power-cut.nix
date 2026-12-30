# The Nix store through a power cut (modules/durable-store.nix).
#
# The box reads a configuration whose input Nix copies into the store, loses
# power 12 s later and reads it again. Without the module the input's files
# come back empty under a valid path, which is what the second box shows.
{ pkgs }:

let
  box = {
    nix.settings.experimental-features = [
      "nix-command"
      "flakes"
    ];
    nix.settings.substituters = pkgs.lib.mkForce [ ];
    environment.systemPackages = [ pkgs.gitMinimal ];
    # On the disk: what Nix writes has to be there after the power cut.
    virtualisation.writableStoreUseTmpfs = false;
    # In memory, as on the box.
    virtualisation.fileSystems."/root/.cache".fsType = "tmpfs";
    virtualisation.fileSystems."/root/.cache".device = "tmpfs";
  };
in
pkgs.testers.nixosTest {
  name = "losos-store-power-cut";

  nodes.durable.imports = [
    box
    ../../modules/durable-store.nix
  ];
  nodes.plain = box;

  testScript = builtins.readFile ./store-power-cut.py;
}
