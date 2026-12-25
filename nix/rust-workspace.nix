# The Rust workspace (Cargo.toml at the root) as Nix sees it: one source
# with every member, because cargo loads them all to read the workspace,
# and one vendored copy of the crates Cargo.lock names, which every Rust
# package here builds from. Its hash is the vendor directory's, so a change
# to Cargo.lock changes it (.github/scripts/fix-hashes.py rewrites it).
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
      ]
      ++ map (m: ./.. + "/${m}") members
    );
  };

  cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
    name = "losos-cargo-vendor";
    src = lib.fileset.toSource {
      root = ./..;
      fileset = lib.fileset.unions [
        ./../Cargo.toml
        ./../Cargo.lock
      ];
    };
    # The branch's vendor hash before the merge:
    # "sha256-MIa0Y+5/IYXF9Sk3KLIAqsSlw/9S1Z4EIBT0ZKgXROE="
    # The branch's vendor hash on its side of the merge:
    # "sha256-DQg6Hr2H2ft6pXiWEdPyM5SLXnQUy4PZd8KlW1URsbQ="
    # The branch's vendor hash on the other side of the merge:
    # "sha256-ijP0CRzzWxFjzZxFj3VdbyVDhuWXk5xzTHB9WnkxtUk="
    hash = "sha256-qu0gHZNLeCC3eB4xem/TKN/0fNn+DTED1F+wtLLeTA8=";
  };

  # The C libraries come from the crates Cargo.lock names, as in every
  # `cargo test` of the shells and CI. nixpkgs' cargoSetupHook would link its
  # own aws-lc and SQLite instead.
  dontCargoUseSystemLibs = true;
}
