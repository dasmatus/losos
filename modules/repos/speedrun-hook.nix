# The hook folder of LosOS Repos's git (`losos-repos serve --hooks`): the
# `reference-transaction` hook that takes the server's own git writes, such
# as a merge, into the repository's speedrun store beside the write.
#
# It is built here rather than written under /var, so it stays read-only to
# LosOS Repos and works with /var mounted noexec: git skips a hook it may
# not execute and says nothing the server reads. A push does not need it,
# the server imports that itself (backend/src/forge/store/mod.rs).
{
  lib,
  writeTextFile,
  runtimeShell,
  git,
  speedrun,
  stateDir,
}:
writeTextFile {
  name = "losos-repos-hooks";
  destination = "/reference-transaction";
  executable = true;
  text = ''
    #!${runtimeShell}
    [ "$1" = committed ] || exit 0
    PATH=${lib.makeBinPath [ git ]}:"$PATH"; export PATH
    # git runs a bare repository's hooks inside it; a worktree's (a
    # merge's) are asked where their repository is.
    case "$PWD" in
      *.git) dir=$PWD ;;
      *) dir=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || exit 0 ;;
    esac
    case "$dir" in ${stateDir}/repositories/*.git) ;; *) exit 0 ;; esac
    RUST_LOG=error ${lib.getExe speedrun} mirror import --store "''${dir%.git}.speedrun" "$dir" </dev/null >/dev/null 2>>${stateDir}/speedrun-mirror.log &
  '';
}
