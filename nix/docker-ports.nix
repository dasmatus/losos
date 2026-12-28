# losos-docker-ports (backend/docker-ports), linked statically: the same
# program is the root service on the box and the only file in the Docker
# plugin (docker-ports-plugin.nix), which has no libraries to load.
{
  pkgs,
  staticRustPlatform ? pkgs.pkgsStatic.rustPlatform,
}:
let
  rustWorkspace = import ./rust-workspace.nix { inherit pkgs; };
in
staticRustPlatform.buildRustPackage {
  pname = "losos-docker-ports";
  inherit (rustWorkspace) src cargoDeps version dontCargoUseSystemLibs;
  buildAndTestSubdir = "backend/docker-ports";
  doCheck = false;
  meta.mainProgram = "losos-docker-ports";
}
