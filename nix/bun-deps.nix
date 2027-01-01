# The one Bun workspace's node_modules (package.json at the root), installed
# by Bun from the root bun.lock: one fixed-output derivation, the Bun
# counterpart of nixpkgs' npm dependency fetch. Only the manifests, the lock
# and the vendored braces go into it, so an edit anywhere else never
# refetches.
#
# $out/node_modules is the hoisted tree `bun install --frozen-lockfile
# --linker hoisted` makes (bunfig.toml asks a checkout for the same), and
# $out/<member>/node_modules holds what one member pins apart from the rest.
# No install scripts run: Playwright's would download browsers, and the
# native tools (Tailwind's oxide, lightningcss) ship their binaries as
# platform packages. After a change to bun.lock, set `hash = lib.fakeHash`,
# build, and paste the hash the error names; .github/scripts/fix-hashes.py
# does that in CI.
#
# A build takes it in with `installFor "<member>"`, the shell lines that copy
# the hoisted tree and that member's own modules over it into the working
# directory, and point their `#!/usr/bin/env node` scripts at Bun: the
# sandbox has neither /usr/bin/env nor Node.
{ pkgs }:
let
  inherit (pkgs) lib;
  root = ./..;
  members = [
    "admin-ui/app"
    "admin-ui/design-system/react"
    "handbook"
    "edge/contracts/wallet"
    "tools/cache-functions"
  ];
in
pkgs.stdenvNoCC.mkDerivation (finalAttrs: {
  # No version: the hash alone says which modules these are, and a release
  # that leaves bun.lock as it is keeps them.
  name = "losos-node-modules";
  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions (
      [
        (root + "/package.json")
        (root + "/bun.lock")
        (root + "/bunfig.toml")
        (root + "/handbook/vendor/braces")
      ]
      ++ map (member: root + "/${member}/package.json") members
    );
  };

  nativeBuildInputs = [ pkgs.bun ];
  # A proxy the builder was given, as nixpkgs' own fetchers take it.
  impureEnvVars = lib.fetchers.proxyImpureEnvVars;

  dontConfigure = true;
  buildPhase = ''
    runHook preBuild
    export HOME=$TMPDIR
    export BUN_INSTALL_CACHE_DIR=$TMPDIR/bun-cache
    # Bun carries its own roots; a builder behind an intercepting proxy hands
    # its CA in as Nix's ssl-cert-file.
    if [ -e /etc/ssl/certs/ca-certificates.crt ]; then
      export NODE_EXTRA_CA_CERTS=/etc/ssl/certs/ca-certificates.crt
    fi
    bun install --frozen-lockfile --ignore-scripts --no-progress --no-save --linker hoisted
    runHook postBuild
  '';
  # The workspace's own links (node_modules/<member> -> ../<member>) point
  # outside $out, so they stay behind.
  installPhase = ''
    runHook preInstall
    mkdir -p $out
    cp -R node_modules $out/
    find $out/node_modules -maxdepth 1 -type l -lname '../*' -delete
    for member in ${lib.concatStringsSep " " members}; do
      if [ -d "$member/node_modules" ]; then
        mkdir -p "$out/$member"
        cp -R "$member/node_modules" "$out/$member/"
      fi
    done
    runHook postInstall
  '';
  # The tree is copied as Bun left it: no shebangs rewritten, no store paths
  # added, so the hash depends on the lock alone.
  dontFixup = true;

  outputHash = "sha256-lBzVjJqxDMLPNc5tKSxsJWPhHMeEx3+rF60eOY763J0=";
  outputHashAlgo = "sha256";
  outputHashMode = "recursive";

  # Copied rather than linked: Docusaurus's bundler keeps caches in
  # node_modules. Bun answers as `node` the way `bun --bun` makes it, by a
  # link named node.
  passthru.installFor = member: ''
    cp -R ${finalAttrs.finalPackage}/node_modules .
    chmod -R u+w node_modules
    if [ -d ${finalAttrs.finalPackage}/${member}/node_modules ]; then
      cp -R ${finalAttrs.finalPackage}/${member}/node_modules/. node_modules/
      chmod -R u+w node_modules
    fi
    mkdir -p "$TMPDIR/bun-as-node"
    ln -sf ${pkgs.bun}/bin/bun "$TMPDIR/bun-as-node/node"
    mapfile -t bins < <(find -L node_modules -path '*/.bin/*' -type f -exec readlink -f {} + | sort -u)
    PATH="$TMPDIR/bun-as-node:$PATH" patchShebangs --build "''${bins[@]}"
  '';
})
