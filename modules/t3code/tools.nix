# The disk of command line agents in every T3 Code machine (guest.nix):
# Codex and OpenCode as their makers build them, on a read-only squashfs
# the runner attaches. Claude Code is not here: it is not free software, so
# LosOS may not pass it on, and each machine downloads it itself.
#
# To move one to a newer release, change its version and its hash
# (`nix store prefetch-file <url>`).
{ pkgs }:
let
  npm =
    {
      name,
      file,
      hash,
    }:
    pkgs.fetchurl {
      url = "https://registry.npmjs.org/${name}/-/${file}.tgz";
      inherit hash;
    };

  codex = npm {
    name = "@openai/codex";
    file = "codex-0.180.0-linux-x64";
    hash = "sha256-I3zkcwZlklxNSdhw2vOiZgWiT9xgmHq8k5xHCFq0RXE=";
  };

  opencode = npm {
    name = "opencode-linux-x64";
    file = "opencode-linux-x64-1.19.6";
    hash = "sha256-N497qCfGPmE5DjW5smM2xWsgK/5xpTHNELSI2ncTIf8=";
  };
in
pkgs.runCommand "losos-t3code-tools.img"
  {
    nativeBuildInputs = [ pkgs.squashfsTools ];
    __structuredAttrs = true;
    # The tools are the guest's, and nothing on the box runs them.
    unsafeDiscardReferences.out = true;
  }
  ''
    mkdir -p tools/bin tools/codex tools/opencode
    # Codex looks for its helpers beside itself. The guest has no sound, so
    # the voice helper stays out.
    tar -xzf ${codex} -C tools/codex --strip-components=3 \
      --exclude='*/codex-resources/voice' package/vendor/x86_64-unknown-linux-musl
    tar -xzf ${opencode} -C tools/opencode --strip-components=1
    ln -s ../codex/bin/codex ../opencode/bin/opencode tools/bin/
    test -x tools/bin/codex
    test -x tools/bin/opencode
    mksquashfs tools $out -all-root -comp zstd -no-progress \
      -processors "$NIX_BUILD_CORES"
  ''
