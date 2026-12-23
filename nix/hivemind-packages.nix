# hivemind's two services, from the one Rust workspace: losos-hivemind
# (modules/hivemind.nix) and losos-volumes, Docker's volumes with copies on
# several boxes (modules/volumes.nix). Their suites run via cargo test in the
# lint lane (crates.json lists the crates).
{ buildRustPackage, rustWorkspace }:
let
  service =
    name: folder:
    buildRustPackage {
      pname = name;
      version = "0.1.0";
      inherit (rustWorkspace) src cargoDeps dontCargoUseSystemLibs;
      buildAndTestSubdir = folder;
      doCheck = false;
      meta.mainProgram = name;
    };
in
{
  losos-hivemind = service "losos-hivemind" "backend/hivemind-server";
  losos-volumes = service "losos-volumes" "backend/volumes";
}
