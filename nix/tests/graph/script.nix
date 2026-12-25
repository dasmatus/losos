# A browser script that imports ./graph/ask.ts, in the store with that file
# beside it: `${import ./graph/script.nix { inherit pkgs; } ./notes-shots.ts}`.
{ pkgs }:
script:
let
  inherit (pkgs) lib;
  tree = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./ask.ts
      script
    ];
  };
in
"${tree}/${baseNameOf script}"
