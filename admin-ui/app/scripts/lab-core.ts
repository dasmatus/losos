#!/usr/bin/env bun
/* Builds one of the Rust crates the pages run as WebAssembly and writes the
 * wasm-bindgen package they import:
 *
 *   bun run lab:core    admin-ui/lab/core      -> src/lab/core-pkg/ (LosOS Diagrams)
 *   bun run rules       backend/password-rules-core -> src/lib/password-rules/pkg/
 *   bun run code-help   backend/code-help-core -> src/lib/code-help/pkg/
 *   bun run settings-help backend/settings-help-core -> src/lib/settings-help/pkg/
 *   bun run formula-help  backend/formula-help-core -> src/lib/formula-help/pkg/
 *   bun run mdx         common's crates/mdx    -> src/mdx/pkg/ (LosOS Office, Notes)
 *   bun run sheets      common's crates/sheets-core -> src/sheets/pkg/ (LosOS Sheets)
 *
 * Needs cargo with the wasm32-unknown-unknown target and wasm-bindgen-cli at
 * exactly the version the crates pin (0.2.127): on PATH, or named by
 * $WASM_BINDGEN. mdx and sheets live in losos-project/common: with
 * $LOSOS_COMMON naming a checkout of it they are built from there, and
 * without it the flake's pinned package (.#losos-mdx-wasm,
 * .#losos-sheets-wasm) is built by nix and copied. The folders it writes
 * are gitignored; `bun run typecheck` and `bun run build` need all three to
 * exist, so run these first. */

interface Crate {
  dir: string;
  wasm: string;
  out: string;
  features?: string;
  /* The flake package to copy when the crate is common's and no checkout
   * of common is named. */
  nix?: string;
}

/* The crates by name. A class slot, not a module constant (the house rule). */
class Crates {
  static readonly #all: Record<string, Crate> = {
    core: { dir: "../lab/core", wasm: "losos_lab_core", out: "src/lab/core-pkg" },
    rules: { dir: "../../backend/password-rules-core", wasm: "losos_password_rules_core", out: "src/lib/password-rules/pkg", features: "web" },
    "code-help": { dir: "../../backend/code-help-core", wasm: "losos_code_help_core", out: "src/lib/code-help/pkg", features: "web" },
    "settings-help": { dir: "../../backend/settings-help-core", wasm: "losos_settings_help_core", out: "src/lib/settings-help/pkg", features: "web" },
    "formula-help": { dir: "../../backend/formula-help-core", wasm: "losos_formula_help_core", out: "src/lib/formula-help/pkg", features: "web" },
    mdx: { dir: "crates/mdx", wasm: "losos_mdx", out: "src/mdx/pkg", features: "wasm", nix: "losos-mdx-wasm" },
    sheets: { dir: "crates/sheets-core", wasm: "losos_sheets_core", out: "src/sheets/pkg", features: "wasm", nix: "losos-sheets-wasm" },
  };
  static get all() { return Crates.#all; }
}

/* common's workspace profile is for its native builds; the wasm packages
 * are built small, as the flake builds them (nix/packages.nix). */
class Release {
  static readonly #size: Record<string, string> = {
    CARGO_PROFILE_RELEASE_OPT_LEVEL: "z",
    CARGO_PROFILE_RELEASE_LTO: "thin",
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS: "1",
    CARGO_PROFILE_RELEASE_STRIP: "true",
  };
  static get size() { return Release.#size; }
}

const which = Bun.argv[2] ?? "core";
const spec = Crates.all[which];
if (!spec) throw new Error(`usage: lab-core.ts [${Object.keys(Crates.all).join("|")}]`);

const app = `${import.meta.dir}/..`;
const common = Bun.env.LOSOS_COMMON;
const out = `${app}/${spec.out}`;

/* The flake's pinned package, copied: common's crate with no checkout. */
async function copyPackage(attr: string): Promise<void> {
  const built = Bun.spawnSync(["nix", "build", "--no-link", "--print-out-paths", `${app}/../..#${attr}`], { stderr: "inherit" });
  if (built.exitCode !== 0) throw new Error(`nix build .#${attr} exited with ${built.exitCode}`);
  const path = built.stdout.toString().trim();
  await Bun.$`rm -rf ${out} && mkdir -p ${out} && cp -r ${path}/. ${out}/ && chmod -R u+w ${out}`;
  console.log(`wrote ${out} from ${path}`);
}

/* cargo, then wasm-bindgen, from a source tree. */
async function buildCrate(crate: string, env: Record<string, string>): Promise<void> {
  // A relative $CARGO_TARGET_DIR is the caller's; else the workspace's
  // target/ for our own crate and the checkout's for common's.
  const given = Bun.env.CARGO_TARGET_DIR;
  const fallback = spec.nix ? `${crate}/target` : `${app}/../../target`;
  const target = given ? (given.startsWith("/") ? given : `${Bun.env.PWD}/${given}`) : fallback;
  const wasm = `${target}/wasm32-unknown-unknown/release/${spec.wasm}.wasm`;
  const run = (cmd: string, args: string[], cwd: string): void => {
    console.log(`$ ${cmd} ${args.join(" ")}`);
    const found = Bun.which(cmd);
    if (found === null) throw new Error(`${cmd}: not found`);
    const r = Bun.spawnSync([found, ...args], { cwd, stdio: ["inherit", "inherit", "inherit"], env: { ...Bun.env, ...env, CARGO_TARGET_DIR: target } });
    if (r.exitCode !== 0) throw new Error(`${cmd} exited with ${r.exitCode}`);
  };
  run("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", ...(spec.features ? ["--features", spec.features] : [])], crate);
  await Bun.$`rm -rf ${out}`;
  await Bun.$`mkdir -p ${out}`;
  run(Bun.env.WASM_BINDGEN || "wasm-bindgen", ["--target", "web", "--out-dir", out, wasm], app);
  console.log(`wrote ${out}`);
}

if (!spec.nix) await buildCrate(`${app}/${spec.dir}`, {});
else if (common) await buildCrate(`${common}/${spec.dir}`, Release.size);
else await copyPackage(spec.nix);
