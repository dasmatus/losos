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

  # Cargo ignores RUSTFLAGS/CARGO_TARGET_<HOST>_RUSTFLAGS for host build scripts
  # and proc-macros when --target x86_64-unknown-linux-musl is passed, so wrap
  # rustc via RUSTC instead (RUSTC_WRAPPER belongs to cargo-auditable). Rust
  # 1.90+ defaults to -C linker-features=+lld and -C link-self-contained=+linker
  # on x86_64-linux, and oxalica's wrapped ld.lld segfaults host build scripts
  # under pkgsStatic, so pass both negatives for host crates. They also link
  # against buildPackages' glibc cc without pkgsStatic's NIX_CFLAGS_LINK=-static.
  hostCc = "${pkgs.buildPackages.stdenv.cc}/bin/${pkgs.buildPackages.stdenv.cc.targetPrefix}cc";
  staticRustcWrapper = pkgs.writeShellScript "rustc-static-host-linker" ''
    target=""
    has_crate_name=0
    next_is_target=0

    for arg in "$@"; do
      if [ "$next_is_target" -eq 1 ]; then
        target="$arg"
        next_is_target=0
        continue
      fi
      case "$arg" in
        --target)
          next_is_target=1
          ;;
        --target=*)
          target="''${arg#--target=}"
          ;;
        --crate-name|--crate-name=*)
          has_crate_name=1
          ;;
      esac
    done

    if [ "$has_crate_name" -eq 1 ] && { [ -z "$target" ] || [ "$target" = "x86_64-unknown-linux-gnu" ]; }; then
      unset NIX_CFLAGS_LINK
      exec "${staticToolchain}/bin/rustc" \
        -C "linker=${hostCc}" \
        -C linker-features=-lld \
        -C link-self-contained=-linker \
        "$@"
    fi
    exec "${staticToolchain}/bin/rustc" "$@"
  '';

  staticRustPlatform = baseStaticRustPlatform // {
    buildRustPackage =
      args:
      let
        addRustc =
          attrs:
          attrs
          // {
            env = (attrs.env or { }) // {
              RUSTC = "${staticRustcWrapper}";
            };
          };
      in
      if builtins.isFunction args then
        baseStaticRustPlatform.buildRustPackage (finalAttrs: addRustc (args finalAttrs))
      else
        baseStaticRustPlatform.buildRustPackage (addRustc args);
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
