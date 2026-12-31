# The owner's handbook: the Docusaurus site in handbook/, built once more
# here so every box carries its own copy at /handbook/ (served LAN-only by
# modules/containers.nix). The same source is published to GitHub Pages by
# .github/workflows/handbook.yml with the default base; this build sets
# LOSOS_HANDBOOK_BASE so every asset and link is rooted under /handbook/.
#
# Why on the box at all: the manual is needed most when the box is reachable
# from the LAN alone, which is also when the internet copy is not. The
# search index is built into the bundle for the same reason.
{
  pkgs,
  lib,
  bunDeps,
}:

pkgs.stdenvNoCC.mkDerivation {
  pname = "losos-handbook";
  version = import ../nix/release.nix;
  # The handbook draws its frame with the admin UI's own components and
  # palette (handbook/src/plugins/web-ui.ts), so those files come along;
  # nothing else of the SPA does, and an edit elsewhere never rebuilds it.
  src = lib.fileset.toSource {
    root = ./..;
    fileset = lib.fileset.unions [
      (lib.fileset.fromSource (lib.cleanSource ./../handbook))
      ./../admin-ui/app/src/components/ui
      ./../admin-ui/app/src/assets/stores
      ./../admin-ui/app/src/components/get-app.tsx
      ./../admin-ui/app/src/components/store-badge.tsx
      ./../admin-ui/app/src/components/hint.tsx
      ./../admin-ui/app/src/components/hint-tip.tsx
      (lib.fileset.fileFilter (f: lib.hasPrefix "cursor-salmon" f.name) ./../admin-ui/app/assets/images)
      ./../admin-ui/app/src/i18n
      ./../admin-ui/app/src/lib/app-stores.ts
      ./../admin-ui/app/src/lib/icon.tsx
      ./../admin-ui/app/src/lib/utils.ts
      ./../admin-ui/app/src/styles/tokens.css
      ./../admin-ui/app/src/styles/theme.css
      ./../admin-ui/app/src/palette
      ./../admin-ui/app/src/styles/dialog.css
      ./../admin-ui/app/src/styles/hint-cursor.css
    ];
  };
  sourceRoot = "source/handbook";

  nativeBuildInputs = [ pkgs.bun ];
  env.LOSOS_HANDBOOK_BASE = "/handbook/";
  # Docusaurus reads the git log for "last updated" stamps when asked; the
  # config does not ask, and there is no .git in the sandbox anyway.
  env.CI = "true";

  configurePhase = ''
    runHook preConfigure
    ${bunDeps.installFor "handbook"}
    runHook postConfigure
  '';
  # `bun run build` is `docusaurus build` on Bun's runtime, which fails on
  # a broken link. The passages are what the box's own AI reads of the
  # handbook (backend/handbook-core); a heading that is not there fails it.
  buildPhase = ''
    runHook preBuild
    export HOME=$TMPDIR
    bun run build
    bun scripts/passages.ts build build/passages
    runHook postBuild
  '';
  # $out is the built site: index.html at the top, hashed assets under
  # assets/, one directory per page with its own index.html.
  installPhase = ''
    runHook preInstall
    cp -r build $out
    runHook postInstall
  '';

  # The workspace's one tree, as for losos-admin-ui (nix/packages.nix).
  passthru.nodeModules = bunDeps;
}
