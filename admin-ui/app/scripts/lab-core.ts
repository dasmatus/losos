#!/usr/bin/env bun
/* Builds one of the Rust crates the pages run as WebAssembly and writes the
 * wasm-bindgen package they import:
 *
 *   bun run lab:core    admin-ui/lab/core      -> src/lab/core-pkg/ (LosOS Diagrams)
 *   bun run mdx         backend/mdx            -> src/mdx/pkg/ (LosOS Office, Notes)
 *   bun run sheets      backend/sheets-core    -> src/sheets/pkg/ (LosOS Sheets)
 *
 * Needs cargo with the wasm32-unknown-unknown target and wasm-bindgen-cli at
 * exactly the version the crates pin (0.2.127): on PATH, or named by
 * $WASM_BINDGEN. The folders it writes are gitignored; `bun run typecheck`
 * and `bun run build` need all three to exist, so run these first. */

interface Crate {
  dir: string;
  wasm: string;
  out: string;
  features?: string;
}

/* The crates by name. A class slot, not a module constant (the house rule). */
class Crates {
  static readonly all: Record<string, Crate> = {
    core: { dir: "../lab/core", wasm: "losos_lab_core", out: "src/lab/core-pkg" },
    mdx: { dir: "../../backend/mdx", wasm: "losos_mdx", out: "src/mdx/pkg", features: "wasm" },
    sheets: { dir: "../../backend/sheets-core", wasm: "losos_sheets_core", out: "src/sheets/pkg", features: "wasm" },
  };
}

const which = Bun.argv[2] ?? "core";
const spec = Crates.all[which];
if (!spec) throw new Error(`usage: lab-core.ts [${Object.keys(Crates.all).join("|")}]`);

const app = `${import.meta.dir}/..`;
const crate = `${app}/${spec.dir}`;
const out = `${app}/${spec.out}`;
// A relative $CARGO_TARGET_DIR is the caller's; else the workspace's target/.
const given = Bun.env.CARGO_TARGET_DIR;
const target = given ? (given.startsWith("/") ? given : `${Bun.env.PWD}/${given}`) : `${app}/../../target`;
const wasm = `${target}/wasm32-unknown-unknown/release/${spec.wasm}.wasm`;

function run(cmd: string, args: string[], cwd: string): void {
  console.log(`$ ${cmd} ${args.join(" ")}`);
  const found = Bun.which(cmd);
  if (found === null) throw new Error(`${cmd}: not found`);
  const r = Bun.spawnSync([found, ...args], { cwd, stdio: ["inherit", "inherit", "inherit"], env: { ...Bun.env, CARGO_TARGET_DIR: target } });
  if (r.exitCode !== 0) throw new Error(`${cmd} exited with ${r.exitCode}`);
}

run("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", ...(spec.features ? ["--features", spec.features] : [])], crate);
await Bun.$`rm -rf ${out}`;
await Bun.$`mkdir -p ${out}`;
run(Bun.env.WASM_BINDGEN || "wasm-bindgen", ["--target", "web", "--out-dir", out, wasm], app);
console.log(`wrote ${out}`);
