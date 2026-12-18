# A crate of losos-project/common (nix/common.nix, the flake's `common`
# input) built for wasm32 with its `wasm` feature, as the wasm-bindgen web
# package the pages import. common's lock has no git dependencies, so it
# vendors from the lock alone. The release profile is the workspace's, so
# the size settings come in through the environment. wasm-bindgen-cli must
# be the version the crates pin (=0.2.127); the CLI refuses a module built
# against another one.
{
  pkgs,
  lib,
  commonSrc,
}:

{ pname, crate }:
pkgs.rustPlatform.buildRustPackage {
  inherit pname;
  version = "0.1.0";
  src = commonSrc;
  cargoLock.lockFile = "${commonSrc}/Cargo.lock";
  nativeBuildInputs = [
    pkgs.wasm-bindgen-cli
    pkgs.lld
  ];
  env = {
    CARGO_PROFILE_RELEASE_OPT_LEVEL = "z";
    CARGO_PROFILE_RELEASE_LTO = "thin";
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS = "1";
    CARGO_PROFILE_RELEASE_STRIP = "true";
  };
  buildPhase = ''
    runHook preBuild
    cargo build --release --offline --target wasm32-unknown-unknown -p ${crate} --features wasm
    runHook postBuild
  '';
  doCheck = false;
  installPhase = ''
    runHook preInstall
    wasm-bindgen --target web --out-dir $out \
      target/wasm32-unknown-unknown/release/${lib.replaceStrings [ "-" ] [ "_" ] crate}.wasm
    runHook postInstall
  '';
}
