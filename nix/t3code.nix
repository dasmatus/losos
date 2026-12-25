# T3 Code 0.1.17 as its makers build it, for the edge that hosts it
# (modules/edge-t3code/). It is one program with node inside, its pages and
# the native libraries it loads. It needs no download when it starts, and
# its own updater is off (modules/edge-t3code/policy.nix).
#
# To move to a newer release, change the version and the hash, and read what
# modules/edge-t3code/ says about how T3 behaves:
#   nix store prefetch-file https://github.com/pingdotgg/t3code/releases/download/v<version>/t3-<version>-linux-x64.tar.gz
#
# T3 Code is MIT licensed, but the program holds Anthropic's agent SDK, which
# is not free software. So it is no output of the flake and no build of CI:
# the operator's own computer fetches it from its makers, and LosOS hands
# out no copy. Cursor's SDK, not free either, is left out: no agent here
# uses it. The archive has no copy of T3's own licence, so it is added; the
# notices of the parts are client/third-party-licenses.json and the licence
# files beside each library.
{ pkgs }:
let
  version = "0.1.17";
  source = "https://github.com/pingdotgg/t3code";
  licence = pkgs.fetchurl {
    url = "https://raw.githubusercontent.com/pingdotgg/t3code/v${version}/LICENSE";
    hash = "sha256-k12PKvDHA/nDlRfuV8xJMLGdAtUzvpMLY/DoL5NhS0M=";
  };
in
pkgs.stdenv.mkDerivation {
  pname = "t3code";
  inherit version;

  src = pkgs.fetchurl {
    url = "${source}/releases/download/v${version}/t3-${version}-linux-x64.tar.gz";
    hash = "sha256-v09ftCfMxE2YD2eIQlL+vI809ZAqwHc0wcrCsrM/My4=";
  };

  # Never asked of a cache, and worth no other builder.
  allowSubstitutes = false;
  preferLocalBuild = true;

  nativeBuildInputs = [ pkgs.patchelf ];
  dontConfigure = true;
  dontBuild = true;
  # The program's own scripts are a part of it, which strip would cut off.
  dontStrip = true;
  dontPatchELF = true;
  dontPatchShebangs = true;

  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib $out/bin
    cp -r . $out/lib/t3code
    cd $out/lib/t3code
    rm -r node_modules/@cursor node_modules/@yuuang/ffi-rs-linux-x64-musl \
      node_modules/@koromix/koffi-linux-x64/musl_x64
    install -m 0444 ${licence} LICENSE
    # The libraries it loads later find what they need among those it has.
    for program in t3 resource-monitor/linux-x64/t3-resource-monitor; do
      patchelf --set-interpreter "$(cat $NIX_CC/nix-support/dynamic-linker)" \
        --set-rpath ${pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib ]} "$program"
    done
    ln -s ../lib/t3code/t3 $out/bin/t3
    runHook postInstall
  '';

  doInstallCheck = true;
  installCheckPhase = ''
    export HOME=$(mktemp -d)
    test "$($out/bin/t3 --version)" = "t3 v${version}"
  '';

  meta = {
    description = "Web and phone client for command line coding agents";
    homepage = source;
    mainProgram = "t3";
    platforms = [ "x86_64-linux" ];
  };
}
