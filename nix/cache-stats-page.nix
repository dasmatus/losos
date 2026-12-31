# The binary cache's stats page (admin-ui/app/src/cache-stats/), the folder
# tools/ghcr-cache serves at /stats. The hosted proxy's Dockerfile builds the
# same page with the same script.
{
  pkgs,
  bunDeps ? import ./bun-deps.nix { inherit pkgs; },
  fonts ? import ./slop-sans { inherit pkgs; },
}:
pkgs.stdenvNoCC.mkDerivation {
  pname = "losos-cache-stats-page";
  version = import ./release.nix;
  src = ../admin-ui/app;
  nativeBuildInputs = [ pkgs.bun ];
  env.LOSOS_FONTS = "${fonts}";
  configurePhase = ''
    runHook preConfigure
    ${bunDeps.installFor "admin-ui/app"}
    runHook postConfigure
  '';
  buildPhase = ''
    runHook preBuild
    export HOME=$TMPDIR
    bun run build:cache-stats --outdir $out
    runHook postBuild
  '';
  dontInstall = true;
  dontFixup = true;
}
