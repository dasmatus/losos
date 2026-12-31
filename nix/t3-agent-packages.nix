# T3 Code's agents away from T3 Code (backend/t3-agent), one crate with two
# programs. Their suites run via cargo test in the lint lane (crates.json
# lists the crate).
#
#   losos-t3-shim    what T3 Code on the edge starts as codex, claude or
#                    opencode, which are links to it here: it goes by the
#                    name it is called.
#   losos-t3-worker  starts the real agent in a box's T3 Code machine. That
#                    is a Debian, so it is linked statically against musl,
#                    like losos-registrar-static in packages.nix, and
#                    modules/t3code/tools.nix puts it on the disk of tools.
{
  pkgs,
  buildRustPackage,
  rustWorkspace,
  staticRustPlatform ? pkgs.pkgsStatic.rustPlatform,
}:
let
  program =
    build: name: more:
    build (
      {
        pname = name;
        version = import ./release.nix;
        inherit (rustWorkspace) src cargoDeps dontCargoUseSystemLibs;
        buildAndTestSubdir = "backend/t3-agent";
        cargoBuildFlags = [
          "--bin"
          name
        ];
        env.CARGO_PROFILE_RELEASE_STRIP = "debuginfo";
        doCheck = false;
        meta.mainProgram = name;
      }
      // more
    );
in
{
  losos-t3-shim = program buildRustPackage "losos-t3-shim" {
    postInstall = ''
      for agent in codex claude opencode; do
        ln -s losos-t3-shim $out/bin/$agent
      done
    '';
  };
  losos-t3-worker = program staticRustPlatform.buildRustPackage "losos-t3-worker" { };
}
