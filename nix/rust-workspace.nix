# The Rust workspace (Cargo.toml at the root) as Nix sees it: one source
# with every member, because cargo loads them all to read the workspace,
# and one vendored copy of the crates Cargo.lock names, which every Rust
# package here builds from (nix/cargo-vendor.nix). A change to Cargo.lock
# changes nothing here.
{ pkgs }:
let
  inherit (pkgs) lib;
  members = [
    "admin-ui/app/pin-gate"
    "admin-ui/app/src-tauri"
    "admin-ui/lab/core"
    "admin-ui/tui"
    "backend"
    "edge/contracts/solana"
    "edge/graph"
    "edge/registrar"
    "edge/vercel"
    "tools/cargo-losos-rules"
    "tools/ghcr-cache"
    "tools/ghcr-cache-core"
    "tools/speedrun"
  ];
in
{
  src = lib.fileset.toSource {
    root = ./..;
    fileset = lib.fileset.unions (
      [
        ./../Cargo.toml
        ./../Cargo.lock
        # What the terminal client's build script reads (admin-ui/tui/build.rs).
        ./../admin-ui/app/src/i18n
        ./../admin-ui/app/src/styles/tokens.css
        ./../admin-ui/app/src/screens/settings/panes.ts
        ./../admin-ui/themes/brand/salmon-128.png
        # The pages' blocks, which code-help-core suggests.
        ./../admin-ui/app/src/pages/blocks.json
        # The options `losos lsp` knows in overrides.nix.
        ./../admin-ui/app/tests/fixtures/options.json
      ]
      ++ map (m: ./.. + "/${m}") members
    );
  };

  # The version every crate shares, which is the release (nix/version.nix).
  inherit ((lib.importTOML ./../Cargo.toml).workspace.package) version;

  cargoDeps = import ./cargo-vendor.nix {
    inherit pkgs;
    lockFile = ./../Cargo.lock;
  };

  # The C libraries come from the crates Cargo.lock names, as in every
  # `cargo test` of the shells and CI. nixpkgs' cargoSetupHook would link its
  # own aws-lc and SQLite instead.
  dontCargoUseSystemLibs = true;
}
