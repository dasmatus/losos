# gcc with lld behind it, as a stdenv fast-build.nix wraps in ccache.
#
# nixpkgs has no lld adapter at this pin, so this mirrors useMoldLinker:
# ld.lld goes into the bintools the cc wrapper searches with -B, and
# -fuse-ld=lld goes on the link line of every derivation and shell built
# from this stdenv (through NIX_CFLAGS_LINK, which the cc wrapper reads
# on each invocation). rustc links through that same `cc`, so it needs
# no flag of its own — and nixpkgs' rustc disables upstream's
# self-contained lld default, so nothing else is competing for the job
# (checked: the link line carries no -fuse-ld before this adds one).
{
  pkgs,
  lib ? pkgs.lib,
}:
let
  bintools = pkgs.stdenv.cc.bintools.override {
    extraBuildCommands = ''
      pushd $out/bin
      ln -s ${pkgs.buildPackages.lld}/bin/${pkgs.stdenv.cc.bintools.targetPrefix}ld.lld ${pkgs.stdenv.cc.bintools.targetPrefix}ld.lld
    ''
    + lib.optionalString (pkgs.stdenv.cc.bintools.targetPrefix != "") ''
      ln -s ${pkgs.stdenv.cc.bintools.targetPrefix}ld.lld ld.lld
    ''
    + ''
      popd
    '';
  };
  withLldBinTools = pkgs.stdenv.override {
    allowedRequisites = null;
    cc = pkgs.stdenv.cc.override { inherit bintools; };
  };
in
pkgs.stdenvAdapters.overrideMkDerivationArgs
  (args: {
    env = (args.env or { }) // {
      NIX_CFLAGS_LINK = toString (args.env.NIX_CFLAGS_LINK or "") + " -fuse-ld=lld";
    };
  })
  withLldBinTools
