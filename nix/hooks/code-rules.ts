// pre-commit's code rules: the TypeScript, text and tree gates on what is
// staged, and cargo losos-rules on the staged Rust.

import { run } from "./run.ts";
import { hookBun, hookCargo } from "./tools.ts";

const lososRules = (args: string[]): Promise<number> =>
  hookCargo(["run", "-q", "-p", "cargo-losos-rules", "--", "losos-rules", ...args]);

/** `staged` is every staged path, `kept` those that still exist. */
export async function hookCodeRules(staged: string[], kept: string[]): Promise<void> {
  if (kept.length > 0) await run("code-rules", () => hookBun(["nix/check-rules.ts", ...kept]));
  await run("tree-rules", () => hookBun(["nix/check-tree.ts"]));
  if (staged.some((path) => /^nix\/(.*-(rules|limit)\.json$|rule-debt\/)/.test(path))) {
    await run("baselines", () => hookBun(["nix/check-baselines.ts"]));
  }

  // A staged baseline is checked whole, against every file it lists.
  const ruled = kept.filter((path) => path.endsWith(".rs") || path.endsWith("Cargo.toml"));
  if (staged.some((path) => /^nix\/(cargo-rules\.json$|rule-debt\/cargo\/)/.test(path))) {
    await run("cargo-rules", () => lososRules([]));
  } else if (ruled.length > 0) {
    await run("cargo-rules", () => lososRules(ruled));
  }

  // A no_std crate has to build with core and alloc alone, its dependencies too.
  if (ruled.length > 0 || staged.includes("Cargo.lock")) {
    await run("no-std", () => lososRules(["--bare"]));
  }
}
