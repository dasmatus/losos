# The crates a Cargo.lock names, vendored without a hash of the whole. The
# lock already holds the SHA-256 of every crate from crates.io, so each is
# fetched by its own; only a Git dependency needs one more, kept by commit in
# nix/cargo-git-hashes.json (.github/scripts/fix-hashes.py writes it). Two
# changes to Cargo.lock then share no line here. nixpkgs' fetchCargoVendor
# unpacks the crates; importCargoLock would not do, because it cannot hold
# two commits of one Git crate.
{ pkgs, lockFile }:
let
  inherit (pkgs) lib;
  hashes = lib.importJSON ./cargo-git-hashes.json;
  locked = lib.filter (package: package ? source) (lib.importTOML lockFile).package;
  crates = lib.filter (package: package ? checksum) locked;

  tarball =
    crate:
    assert lib.assertMsg (
      crate.source == "registry+https://github.com/rust-lang/crates.io-index"
    ) "${crate.name}: nix/cargo-vendor.nix knows crates.io and Git, not ${crate.source}";
    pkgs.fetchurl {
      name = "crate-${crate.name}-${crate.version}.tar.gz";
      url = "https://static.crates.io/crates/${crate.name}/${crate.version}/download";
      sha256 = crate.checksum;
    };

  # Commit to repository; the crates of one repository share a commit.
  repositories = lib.listToAttrs (
    map (
      package:
      let
        parts = builtins.match "git\\+([^?#]+)([?][^#]*)?#(.*)" package.source;
      in
      lib.nameValuePair (lib.last parts) (lib.head parts)
    ) (lib.filter (package: lib.hasPrefix "git+" package.source) locked)
  );
  trees = lib.mapAttrs (
    rev: url:
    pkgs.fetchgit {
      name = "cargo-git-${builtins.substring 0 8 rev}";
      inherit url rev;
      hash = hashes.${rev} or lib.fakeHash;
      fetchSubmodules = true;
    }
  ) repositories;

  # The folder fetchCargoVendor's own download step would have made. The
  # trees are copied: its unpacker leaves out links that lead out of a tree,
  # and would take every link in a linked tree for one.
  staging = pkgs.runCommand "losos-cargo-vendor-staging" { } ''
    mkdir -p $out/git
    cp ${lockFile} $out/Cargo.lock
    ln -s ${
      pkgs.linkFarm "losos-cargo-tarballs" (
        map (crate: {
          name = "${crate.name}-${crate.version}.tar.gz";
          path = tarball crate;
        }) crates
      )
    } $out/tarballs
    ${lib.concatStrings (
      lib.mapAttrsToList (rev: tree: "cp -r ${tree} $out/git/${rev}\n") trees
    )}
  '';
in
(pkgs.rustPlatform.fetchCargoVendor {
  name = "losos-cargo";
  hash = lib.fakeHash;
}).overrideAttrs
  (old: {
    vendorStaging = staging;
    passthru = (old.passthru or { }) // {
      inherit trees;
    };
  })
