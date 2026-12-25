# losos-docker-ports (backend/docker-ports), linked statically: the same
# program is the root service on the box and the only file in the Docker
# plugin (docker-ports-plugin.nix), which has no libraries to load.
{ pkgs }:
let
  rustWorkspace = import ./rust-workspace.nix { inherit pkgs; };
in
pkgs.pkgsStatic.rustPlatform.buildRustPackage {
  pname = "losos-docker-ports";
  version = "0.1.0";
  inherit (rustWorkspace) src cargoDeps dontCargoUseSystemLibs;
  buildAndTestSubdir = "backend/docker-ports";
  doCheck = false;
  meta.mainProgram = "losos-docker-ports";
}
