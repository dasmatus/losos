# Rust 1.101.0 toolchains from oxalica/rust-overlay. mkRustBin is a bin
# package, not a nixpkgs overlay, so nixpkgs' own Rust packages stay cached.
{
  pkgs,
  rust-overlay,
}:

let
  rustBin = rust-overlay.lib.mkRustBin { } pkgs;
  version = "1.101.0";

  toolchain = rustBin.stable.${version}.default.override {
    targets = [
      "wasm32-unknown-unknown"
      "wasm32v1-none"
    ];
  };

  devToolchain = rustBin.stable.${version}.default.override {
    extensions = [
      "rust-src"
      "rust-analyzer"
    ];
    targets = [
      "wasm32-unknown-unknown"
      "wasm32v1-none"
    ];
  };

  staticToolchain = rustBin.stable.${version}.minimal.override {
    targets = [ "x86_64-unknown-linux-musl" ];
  };

  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };

  staticRustPlatform = pkgs.pkgsStatic.makeRustPlatform {
    cargo = staticToolchain;
    rustc = staticToolchain;
  };
in
{
  inherit
    version
    toolchain
    devToolchain
    staticToolchain
    rustPlatform
    staticRustPlatform
    ;
}
