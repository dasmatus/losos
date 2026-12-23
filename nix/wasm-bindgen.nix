# The wasm-bindgen CLI of the version a Cargo.lock names. The CLI refuses a
# module built against any other version, and nixpkgs' plain wasm-bindgen-cli
# is whichever is newest, so moving nixpkgs would break every wasm package.
# nixpkgs keeps the older versions under their own names.
{ pkgs, lockFile }:
let
  inherit (pkgs) lib;
  packages = (lib.importTOML lockFile).package;
  inherit (lib.findFirst (p: p.name == "wasm-bindgen") null packages) version;
  attr = "wasm-bindgen-cli_${lib.replaceStrings [ "." ] [ "_" ] version}";
in
pkgs.${attr} or (throw "nixpkgs has no ${attr}, which ${toString lockFile} needs: move wasm-bindgen there to a version it has")
