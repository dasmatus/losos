#!/usr/bin/env bun
// check-pins: flake.lock, devenv.yaml and devenv.lock pin the same inputs.
//
//   bun nix/check-pins.ts
//
// devenv runs standalone (devenv.nix says why), so two lock files pin
// nixpkgs and rust-overlay: flake.lock the ones that build the appliance,
// devenv.lock the ones whose rustc lints and tests it, and devenv.yaml names
// the revs devenv.lock was made from. Nothing in either tool keeps them in
// step, and when they drift a tree is clippy-clean in one and fails in the
// other. devenv's `check-pins`, CI's `pins` job and the pre-commit hook all
// run this.
//
// It also holds every remote `git+` input of flake.lock to a shallow fetch
// (`?shallow=1`): Nix otherwise clones the dependency's whole history to
// build one commit. An input that truly needs the history (`revCount`, a
// `git describe`) opts out by naming `shallow=0` in its URL.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

function rev(lockPath: string, input: string): string {
  const data = JSON.parse(readFileSync(lockPath, "utf8")) as {
    nodes?: Record<string, { locked?: { rev?: string } }>;
  };
  const value = data.nodes?.[input]?.locked?.rev;
  if (typeof value !== "string" || value.length === 0) {
    throw new Error(`${input} rev not found in ${lockPath}`);
  }
  return value;
}

function yamlRev(input: string): string {
  const lines = readFileSync("devenv.yaml", "utf8").split("\n");
  const start = lines.findIndex((line) => line === `  ${input}:`);
  if (start < 0) throw new Error(`${input} not found in devenv.yaml`);
  for (let index = start + 1; index < lines.length; index++) {
    const line = lines[index] ?? "";
    if (/^\S/.test(line)) break;
    if (/^ {2}\S/.test(line)) break;
    const url = line.match(/^ {4}url:\s*(\S+)/)?.[1];
    if (url === undefined) continue;
    const found = url.match(/[0-9a-f]{40}/)?.[0];
    if (found === undefined) throw new Error(`${input} rev not found in devenv.yaml`);
    return found;
  }
  throw new Error(`${input} rev not found in devenv.yaml`);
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

const inputs = ["nixpkgs", "rust-overlay"];
const pins = inputs.map((input) => ({
  input,
  flake: rev("flake.lock", input),
  yaml: yamlRev(input),
  devenv: rev("devenv.lock", input),
}));
const wrong = pins.filter((pin) => pin.flake !== pin.yaml || pin.flake !== pin.devenv);

if (wrong.length > 0) {
  process.stderr.write("pins disagree:\n");
  for (const pin of wrong) {
    process.stderr.write(`  ${pin.input}:\n`);
    process.stderr.write(`    flake.lock  ${pin.flake}\n`);
    process.stderr.write(`    devenv.yaml ${pin.yaml}\n`);
    process.stderr.write(`    devenv.lock ${pin.devenv}\n`);
  }
  process.stderr.write(
    "Bump them together: nix flake update nixpkgs rust-overlay, copy the revs\n",
  );
  process.stderr.write("into devenv.yaml, then devenv update.\n");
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

const summary = pins.map((pin) => `${pin.input} ${pin.flake}`).join(", ");
console.log(
  `pins agree across flake.lock, devenv.yaml and devenv.lock (${summary})`,
);
