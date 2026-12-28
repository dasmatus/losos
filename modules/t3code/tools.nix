# The disk of command line agents in the T3 Code machine (guest.nix):
# Codex and OpenCode as their makers build them, on a read-only squashfs
# the runner attaches, and Bun for projects and downloads. t3os is
# here too (t3os.nix). Claude Code is not: it is not free software, so LosOS
# may not pass it on, and the machine downloads it itself. `worker`,
# LosOS's own, starts these agents for the edge's T3 Code (worker.nix).
#
# To move one to a newer release, change its version (versions.nix, which
# the edge's T3 Code reads too) and its hash (`nix store prefetch-file <url>`).
{
  pkgs,
  worker ? null,
}:
let
  versions = import ./versions.nix;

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
    file = "codex-${versions.codex}-linux-x64";
    hash = "sha256-I3zkcwZlklxNSdhw2vOiZgWiT9xgmHq8k5xHCFq0RXE=";
  };

  opencode = npm {
    name = "opencode-linux-x64";
    file = "opencode-linux-x64-${versions.opencode}";
    hash = "sha256-N497qCfGPmE5DjW5smM2xWsgK/5xpTHNELSI2ncTIf8=";
  };
  # The build for processors without AVX2 too: a box can be an old mini-PC.
  bun = npm {
    name = "@oven/bun-linux-x64-baseline";
    file = "bun-linux-x64-baseline-${versions.bun}";
    hash = "sha256-oLMedfU9R5P733aoo/mnq6A6AOGFewgp4PH1Zt80lz4=";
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
    mkdir -p tools/bin tools/codex tools/opencode tools/bun
    # Codex looks for its helpers beside itself. The guest has no sound, so
    # the voice helper stays out.
    tar -xzf ${codex} -C tools/codex --strip-components=3 \
      --exclude='*/codex-resources/voice' package/vendor/x86_64-unknown-linux-musl
    tar -xzf ${opencode} -C tools/opencode --strip-components=1
    ln -s ../codex/bin/codex ../opencode/bin/opencode tools/bin/
    # Bun acts by the name it is called: as `node` it runs Node's scripts.
    tar -xzf ${bun} -C tools/bun --strip-components=1
    for name in bun bunx node; do ln -s ../bun/bin/bun tools/bin/$name; done
    cp -R ${import ./t3os.nix { inherit pkgs; }} tools/t3os
    chmod -R u+w tools/t3os
    ${pkgs.lib.optionalString (worker != null) "install -m 0755 ${worker}/bin/losos-t3-worker tools/bin/"}
    test -x tools/bin/codex
    test -x tools/bin/opencode
    test -x tools/bin/bun
    mksquashfs tools $out -all-root -comp zstd -no-progress \
      -processors "$NIX_BUILD_CORES"
  ''
