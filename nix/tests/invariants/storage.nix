# ../invariants.nix for the storage a box sells (modules/docker/storage.nix):
# true, or a throw that says what is lost.
{ lib, mesh, must }:

let
  places = lib.count (lib.hasInfix ":store-") (
    lib.splitString "\n" mesh.lososInternal.tunnelEntries
  );
in
assert must (!mesh.lososInternal.storageHost)
  "a mesh box with sharing off offers storage for sale: a stranger's volume would land on a disk its owner does not share";
assert must (places == 16)
  "a mesh box with sharing off has ${toString places} storage places in its tunnel instead of 16: orders already paid for run on, and nobody can reach them";
assert must (mesh.systemd.services ? losos-storage-image)
  "a mesh box does not load the image that serves storage it sold: every order there would be paid back";
true
