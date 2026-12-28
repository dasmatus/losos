# A Mesh CI job sees the box's store in place of its image's, so the box's
# system holds the image's programs (nix/ci-base-image.nix). The VM test
# cannot tell: its boxes see the whole store of the machine that built them.
{
  lib,
  must,
  self,
}:
let
  # Mesh CI runs only on a box that shares its storage with a mesh.
  sharing =
    (self.nixosConfigurations.install.extendModules {
      modules = [
        {
          losos.cluster.enable = lib.mkForce true;
          losos.sharingMyStorage = lib.mkForce true;
        }
      ];
    }).config;
  contents = map toString sharing.losos.ci.pmPlugin.baseImageContents;
  kept = map toString sharing.system.extraDependencies;
  lost = lib.subtractLists kept contents;
in
assert must sharing.lososInternal.ci.live
  "Mesh CI is off on a box that shares with a mesh, so its image is not checked";
assert must (contents != [ ] && lost == [ ])
  "a box in the mesh does not hold these programs of Mesh CI's job image: ${toString lost}. Jobs then fail to find them";
true
