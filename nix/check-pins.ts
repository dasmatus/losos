#!/usr/bin/env bun
// check-pins: flake.lock, devenv.yaml and devenv.lock pin the same nixpkgs.
//
//   bun nix/check-pins.ts
//
// devenv runs standalone (devenv.nix says why), so two lock files pin
// nixpkgs: flake.lock the one that builds the appliance, devenv.lock the one
// whose rustc lints and tests it, and devenv.yaml names the rev devenv.lock
// was made from. Nothing in either tool keeps them in step, and when they
// drift a tree is clippy-clean in one and fails in the other. devenv's
// `check-pins`, CI's `pins` job and the pre-commit hook all run this.
//
// It also holds every remote `git+` input of flake.lock to a shallow fetch
// (`?shallow=1`): Nix otherwise clones the dependency's whole history to
// build one commit. An input that truly needs the history (`revCount`, a
// `git describe`) opts out by naming `shallow=0` in its URL.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

function rev(lockPath: string): string {
  const data = JSON.parse(readFileSync(lockPath, "utf8")) as {
    nodes?: { nixpkgs?: { locked?: { rev?: string } } };
  };
  const value = data.nodes?.nixpkgs?.locked?.rev;
  if (typeof value !== "string" || value.length === 0) {
    throw new Error(`nixpkgs rev not found in ${lockPath}`);
  }
  return value;
}

type LockNode = {
  locked?: { type?: string; url?: string };
  original?: { shallow?: boolean };
};

/** Remote git inputs that fetch the whole history without asking for it. */
function deepGitInputs(lockPath: string): string[] {
  const data = JSON.parse(readFileSync(lockPath, "utf8")) as {
    nodes?: Record<string, LockNode>;
  };
  return Object.entries(data.nodes ?? {})
    .filter(([, node]) => node.locked?.type === "git")
    .filter(([, node]) => !(node.locked?.url ?? "").startsWith("file:"))
    .filter(([, node]) => node.original?.shallow === undefined)
    .map(([name]) => name);
}

const root = resolve(dirname(import.meta.path), "..");
process.chdir(root);

const lock = rev("flake.lock");
const yamlMatch = readFileSync("devenv.yaml", "utf8").match(/[0-9a-f]{40}/);
const yaml = yamlMatch?.[0] ?? "";
const dlock = rev("devenv.lock");

if (lock !== yaml || lock !== dlock) {
  process.stderr.write("nixpkgs pins disagree:\n");
  process.stderr.write(`  flake.lock  ${lock}\n`);
  process.stderr.write(`  devenv.yaml ${yaml}\n`);
  process.stderr.write(`  devenv.lock ${dlock}\n`);
  process.stderr.write(
    "Bump all three together: nix flake update nixpkgs, copy the rev into\n",
  );
  process.stderr.write("devenv.yaml, then devenv update.\n");
  process.exit(1);
}

const deep = deepGitInputs("flake.lock");
if (deep.length > 0) {
  process.stderr.write(`flake inputs fetched with their whole history: ${deep.join(", ")}\n`);
  process.stderr.write(
    "Add &shallow=1 to each URL (or &shallow=0 where the history is needed),\n",
  );
  process.stderr.write("then nix flake lock.\n");
  process.exit(1);
}

console.log(
  `nixpkgs pin agrees across flake.lock, devenv.yaml and devenv.lock (${lock})`,
);
