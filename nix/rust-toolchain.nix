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

  baseStaticRustPlatform = pkgs.pkgsStatic.makeRustPlatform {
    cargo = staticToolchain;
    rustc = staticToolchain;
  };

  # Rust 1.90+ defaults to rustc's self-contained lld on x86_64-linux, whose
  # oxalica wrapper reads NIX_LDFLAGS (musl flags in pkgsStatic) for host build
  # scripts and makes them segfault. Disable that linker for the host target.
  staticRustPlatform = baseStaticRustPlatform // {
    buildRustPackage =
      args:
      let
        addRustflags =
          attrs:
          attrs
          // {
            env = (attrs.env or { }) // {
              CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS =
                "-C force-frame-pointers=yes -C link-self-contained=-linker";
            };
          };
      in
      if builtins.isFunction args then
        baseStaticRustPlatform.buildRustPackage (finalAttrs: addRustflags (args finalAttrs))
      else
        baseStaticRustPlatform.buildRustPackage (addRustflags args);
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
