# hivemind's two services from the one Rust workspace: losos-hivemind
# (modules/hivemind.nix) and losos-volumes, Docker's volumes with copies on
# several boxes (modules/volumes.nix); and losos-db, which copies a service's
# tables for the backup while it runs, with losos-copy-db (nix/copy-db.nix) to
# run it as the tables' owner. Their suites run via cargo test in the
# lint lane (crates.json lists the crates).
{
  pkgs,
  buildRustPackage,
  rustWorkspace,
}:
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
  losos-db = service "losos-db" "backend/db";
in
{
  inherit losos-db;
  losos-hivemind = service "losos-hivemind" "backend/hivemind-server";
  losos-volumes = service "losos-volumes" "backend/volumes";
  losos-copy-db = pkgs.callPackage ./copy-db.nix { inherit losos-db; };
}
