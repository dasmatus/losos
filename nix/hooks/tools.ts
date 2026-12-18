// Finding the tools the hooks run: the flake's pinned cargo, programs from
// the flake's nixpkgs when they are not on PATH, and bend.

import { constants as fsConstants, statSync } from "node:fs";
import * as path from "node:path";
import { spawnC } from "./spawn.ts";
import { hookFlake, hookRoot } from "./state.ts";

export function findOnPath(prog: string): string | null {
  for (const dir of (process.env.PATH ?? "").split(":")) {
    if (!dir) continue;
    const p = path.join(dir, prog);
    try {
      const st = statSync(p);
      if (st.isFile() && (st.mode & fsConstants.X_OK) !== 0) return p;
    } catch {
      // not here
    }
  }
  return null;
}

// cargo from the flake's pinned toolchain, the rustc CI lints, tests and
// ships with: the one on PATH inside devenv or nix develop, else the flake's
// CI shell. A cargo from elsewhere (rustup) is a different compiler, and its
// clippy can disagree with CI's; it is used only when there is no nix.
export async function hookCargo(args: string[]): Promise<number> {
  const found = findOnPath("cargo");
  if (found?.startsWith("/nix/store/")) return spawnC(["cargo", ...args]);
  if (findOnPath("nix")) {
    // `cargo clippy` resolves rustc (and, via rustup, cargo-clippy can pick
    // rustup's clippy-driver) from the environment it inherits; on a machine
    // with rustup installed it can silently use the rustup toolchain instead
    // of the flake's, which misses targets such as wasm32-unknown-unknown and
    // differs in version. Pin RUSTC and invoke the flake's cargo-clippy
    // directly for clippy runs.
    const prog = args[0] === "clippy" ? "cargo-clippy" : "cargo";
    return spawnC([
      "nix",
      "develop",
      `${hookFlake()}#ci`,
      "-c",
      "bash",
      "-c",
      'export RUSTC="$(command -v rustc)"; exec "$@"',
      prog,
      prog,
      ...args,
    ]);
  }
  if (found) {
    console.error(`note: ${found} is not the flake's toolchain; CI may disagree`);
    return spawnC(["cargo", ...args]);
  }
  console.error("cargo is not on PATH and nix is not installed: enter devenv shell or nix develop");
  return 127;
}

// The argv that runs a program from the flake's nixpkgs when it is not on
// PATH, or null when there is no way to run it.
export function toolArgv(prog: string, attr: string, args: string[]): string[] | null {
  if (findOnPath(prog)) return [prog, ...args];
  if (findOnPath("nix"))
    return ["nix", "shell", "--inputs-from", hookFlake(), `nixpkgs#${attr}`, "-c", prog, ...args];
  return null;
}

/** hook_tool <program> <nixpkgs attribute> <args…>: a program from the
 *  flake's nixpkgs when it is not on PATH. */
export async function hookTool(prog: string, attr: string, ...args: string[]): Promise<number> {
  const argv = toolArgv(prog, attr, args);
  if (!argv) {
    console.error(`${prog} is not on PATH and nix is not installed`);
    return 127;
  }
  return spawnC(argv);
}

export function hookBun(args: string[]): Promise<number> {
  return hookTool("bun", "bun", ...args);
}

/** bend, the law gate's compiler (`bend PROOF.bend`, nix/bend.nix). Not in
 *  nixpkgs, so only the devenv shell — which pins the flake's 2.0.40 — puts
 *  it on PATH. A caller finding null fails loudly, never passes silently; a
 *  hand-installed bend may be newer than the pin and disagree with the gate. */
export function hookBendArgv(args: string[]): string[] | null {
  const found = findOnPath("bend");
  return found ? [found, ...args] : null;
}

// Make the flake's GitHub-hosted inputs resolvable where GitHub's tarball
// endpoint is not (a proxy that allows git but not codeload): fetch the
// locked rev over git and add it to the store under the locked NAR hash.
// A no-op where the inputs fetch normally or are already in the store.
export async function hookInputs(): Promise<number> {
  if (!findOnPath("python3")) return 0;
  return spawnC(["python3", path.join(hookRoot(), "nix/hooks/flake-inputs.py"), hookRoot()]);
}
