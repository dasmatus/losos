# What an offline install needs from the flake, without cloning or fetching.
#
# nix/tests/iso-install.nix and nix/tests/installer-edge.nix spell out why:
# a bare git mirror of this tree for LOSOS_FLAKE_URL=file://… (what stands in
# for GitHub in a test), the same tree as one file for a medium, and every
# flake input's source under the NAR hash flake.lock pins, so evaluating the
# clone touches no network. losos-disk-iso puts the bundle and the sources on
# the medium squashfs beside the install system's closure.
{
  self,
  pkgs,
}:

let
  inherit (pkgs) lib;

  walk = inputs: lib.concatMap (i: [ i.outPath ] ++ walk (i.inputs or { })) (lib.attrValues inputs);

  repo = pkgs.runCommand "losos-repo" { nativeBuildInputs = [ pkgs.git ]; } ''
    cp -r ${self} tree
    chmod -R u+w tree
    cd tree
    git init -q -b main
    # A commit starts `git maintenance run --auto --detach`, whose repack
    # renames packs under the clone below ("failed to copy file to …tmp_pack").
    git config maintenance.auto false
    git add -A
    git -c user.name=losos -c user.email=losos@local commit -qm tree
    git clone -q --bare . $out
    # One pack: a clone copies it as it is, where loose objects are compressed
    # again. One thread, so that two builds make the same pack.
    git -C $out -c pack.threads=1 repack -a -d -q
  '';

  inherit (self.packages.${pkgs.stdenv.hostPlatform.system}) speedrun;

  # The pull requests' pictures are most of the tree, and no box reads them.
  bundle = pkgs.runCommand "losos-repo.bundle" { nativeBuildInputs = [ speedrun ]; } ''
    cp -r ${self} tree
    chmod -R u+w tree
    rm -rf tree/.github/screenshots
    speedrun bundle create tree bundle
    speedrun bundle extract bundle back
    diff -r --no-dereference tree back
    mv bundle $out
  '';

  inputSources = lib.unique (walk (removeAttrs self.inputs [ "self" ]));
in
{
  inherit repo inputSources;

  # losos.installer of a medium that carries the tree. The URL brings the
  # bundle into the medium's closure.
  installer = {
    bundledFlakeUrl = "speedrun+file://${bundle}";
    inherit speedrun;
  };
}
