# ../invariants.nix for the virtual machines a box hosts for renters
# (modules/docker/machines.nix), and ./t3code.nix for the owner's own: true,
# or a throw that says what is lost.
{
  lib,
  mesh,
  must,
  self,
}:

let
  places = lib.count (lib.hasInfix ":vm-") (lib.splitString "\n" mesh.lososInternal.machineTunnels);
in
assert must (!mesh.lososInternal.vmHost)
  "the mesh box of this check offers machines, so it no longer shows what a box with sharing off does";
assert must (places == 16)
  "a mesh box with sharing off has ${toString places} machine places in its tunnel instead of 16: machines already paid for run on, and nobody can reach them";
assert import ./t3code.nix { inherit lib self must; };
true
