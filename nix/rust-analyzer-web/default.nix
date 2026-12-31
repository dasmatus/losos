# rust-analyzer in WebAssembly, for the hints in LosOS Repos' diffs. Nobody
# publishes one: Mason's registry has programs for Linux, macOS and Windows
# only. It is built from the source nixpkgs builds rust-analyzer from, with
# browser.patch and the crate in this folder added, and packed like an npm
# package, so the Mason plugin (backend/plugins/mason) keeps it as it keeps the
# ones it downloads. Rust's own library goes in as source, because the names
# of its functions' parameters come from there.
{
  pkgs,
  rustPlatform ? pkgs.rustPlatform,
}:
let
  inherit (pkgs) lib;
  upstream = pkgs.rust-analyzer-unwrapped;
  # The version rust-analyzer's own Cargo.lock names; the build says so when
  # moving nixpkgs changes it.
  wasm-bindgen = pkgs.wasm-bindgen-cli_0_2_122;
  ours = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ../../Cargo.toml
      ../../backend/code-hints-core
      ../../backend/fields
      ./Cargo.toml
      ./src
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "losos-rust-analyzer-web";
  inherit (upstream) version src cargoDeps;
  patches = [ ./browser.patch ];
  nativeBuildInputs = [
    pkgs.lld
    wasm-bindgen
  ];
  # After cargoSetupHook has compared the lock with the vendored crates; the
  # crates added here have no others of their own.
  preBuild = ''
    cp -r --no-preserve=mode ${ours} ../losos
    cp -r --no-preserve=mode ${./.} crates/losos-web
  '';
  # A thread in a browser starts with 1 MiB of stack, a tenth of what
  # rust-analyzer is used to.
  env.RUSTFLAGS = "-Clink-arg=-zstack-size=8388608";
  buildPhase = ''
    runHook preBuild
    cargo build --release --offline --target wasm32-unknown-unknown -p losos-rust-analyzer-web
    runHook postBuild
  '';
  doCheck = false;
  installPhase = ''
    runHook preInstall
    mkdir -p package/std $out
    wasm-bindgen --target no-modules --no-typescript --out-dir package --out-name server \
      target/wasm32-unknown-unknown/release/losos_rust_analyzer_web.wasm
    for part in core alloc std; do
      (cd ${rustPlatform.rustLibSrc} && find $part/src -name '*.rs' \
        -not -path '*/tests/*' -not -path '*/benches/*' -not -name 'tests.rs' -print0 |
        tar --null -T - -c) | tar -x -C package/std
    done
    tar --sort=name --mtime=@1 --owner=0 --group=0 --numeric-owner -c package |
      gzip -9n > $out/rust-analyzer.tgz
    echo ${upstream.version} > $out/version
    runHook postInstall
  '';
  meta.license = with lib.licenses; [
    mit
    asl20
    agpl3Plus
  ];
}
