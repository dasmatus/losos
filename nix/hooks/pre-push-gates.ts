// pre-push's diff-aware gates over the commits being pushed: pre-commit's
// gates plus the slower tests, wasm lint, builds and VM tests.

import { spawnSync } from "node:child_process";
import {
  addSkipped,
  type CheckFn,
  hookBun,
  hookCargo,
  hookCrates,
  hookCratesFor,
  hookEvalChecks,
  hookFlake,
  hookFmtAll,
  hookLanes,
  hookNix,
  laneOn,
  logLine,
  run,
  runParallel,
} from "./lib.ts";
import {
  botsTriggers,
  checkBots,
  checkCommits,
  checkHandbook,
  checkHookProof,
  checkHookProofsGuard,
  checkLabeler,
  checkPrIssueLink,
  prIssueLinkTriggers,
  touchesHookProof,
} from "./pre-push-checks.ts";
import type { VmHelpers } from "./pre-push-vm.ts";

const shortSha = (sha: string): string =>
  String(spawnSync("git", ["rev-parse", "--short", sha], { encoding: "utf8" }).stdout ?? "").trim();

/** Run every gate for one ref update. */
export async function prePushGates(opts: {
  changed: string[];
  base: string;
  localSha: string;
  vm: VmHelpers;
}): Promise<void> {
  const { changed, base, localSha, vm } = opts;
  await hookLanes(changed.join("\n"));

  // The cheap checks, diff-aware, run together; the cargo and nix checks
  // below stay sequential. `commits` and `hook-proofs-guard` always run;
  // the rest only when the push changed what they read.
  const parallelChecks: Array<[string, string[] | CheckFn, ...string[]]> = [
    ["commits", () => checkCommits(base, localSha)],
    ["hook-proofs-guard", () => checkHookProofsGuard(localSha)],
  ];
  if (changed.some((l) => l.startsWith(".github/labeler/"))) parallelChecks.push(["labeler", checkLabeler]);
  if (changed.some((l) => prIssueLinkTriggers.includes(l)))
    parallelChecks.push(["pr-issue-link", checkPrIssueLink]);
  if (changed.some((l) => botsTriggers.includes(l))) parallelChecks.push(["bots", checkBots]);
  if (touchesHookProof(changed)) parallelChecks.push(["hook-proof-test", checkHookProof]);
  if (changed.some((l) => l.startsWith("handbook/"))) parallelChecks.push(["handbook-check", checkHandbook]);
  await runParallel(parallelChecks);

  if (laneOn("rust")) {
    await run("rustfmt", hookFmtAll);
    const crates = hookCratesFor(changed.join("\n"));
    for (const c of crates) {
      await run(
        `clippy:${c}`,
        async (crate: string) =>
          hookCargo([
            "clippy",
            "--manifest-path",
            `${crate}/Cargo.toml`,
            "--all-targets",
            "--",
            "-D",
            "warnings",
          ]),
        c,
      );
    }
    for (const c of crates) {
      // The Solana program's suite runs what `cargo build-sbf` makes; CI's
      // solana job builds it with Anza's tools, which this hook does not
      // install.
      if (c === "edge/contracts/solana") continue;
      await run(`test:${c}`, (crate: string) => hookCargo(["test", "--manifest-path", `${crate}/Cargo.toml`]), c);
    }
  }

  // The code rules and the no_std build, over the whole workspace. A merge
  // runs no pre-commit, and pre-commit's `cargo-rules` reads staged files only.
  await run("code-rules-all", () => hookBun(["nix/check-code.ts"]));
  if (changed.some((l) => /\.rs$|(^|\/)Cargo\.(toml|lock)$|^nix\/(cargo-rules\.json$|rule-debt\/)/.test(l))) {
    const rules = ["run", "-q", "-p", "cargo-losos-rules", "--", "losos-rules"];
    await run("cargo-rules-all", () => hookCargo(rules));
    await run("no-std", () => hookCargo([...rules, "--bare"]));
  }

  // The tear property suites, CI's tear job. The rust lane runs them as
  // test:<crate> when it reaches those crates; the passed-on-this-tree mark
  // then makes these a no-op, so the lane adds coverage without a re-run.
  if (laneOn("tear")) {
    await run("test:backend/tear", () =>
      hookCargo(["test", "--manifest-path", "backend/tear/Cargo.toml"]),
    );
    await run("test:tools/speedrun/speedrun-tests", () =>
      hookCargo(["test", "--manifest-path", "tools/speedrun/speedrun-tests/Cargo.toml"]),
    );
  }

  // Native app rustfmt, sequential with the other cargo checks; CI's
  // native-app.yml fmt step. Clippy and test need WebKitGTK; CI-only.
  if (changed.some((l) => l.startsWith("admin-ui/app/src-tauri/"))) {
    await run("native-app-fmt", () =>
      hookCargo(["fmt", "--manifest-path", "admin-ui/app/src-tauri/Cargo.toml", "--", "--check"]),
    );
  }

  if (laneOn("wasm")) {
    // One crate's clippy for wasm32, `-D warnings`.
    const wasm = (crate: string, ...flags: string[]): Promise<number> => {
      logLine(`── ${crate} (wasm32)`);
      const target = ["--target", "wasm32-unknown-unknown", ...flags];
      return hookCargo(["clippy", "--manifest-path", `${crate}/Cargo.toml`, ...target, "--", "-D", "warnings"]);
    };
    const wasmClippy = async (): Promise<number> => {
      for (const c of hookCrates().filter((c) => c.startsWith("backend/plugins/"))) {
        if ((await wasm(c, "--all-targets")) !== 0) return 1;
      }
      if ((await wasm("admin-ui/lab/core", "--lib")) !== 0) return 1;
      for (const crate of ["password-rules-core", "code-help-core", "settings-help-core", "formula-help-core"]) {
        if ((await wasm(`backend/${crate}`, "--features", "web", "--lib")) !== 0) return 1;
      }
      // The TUI's wasm build is nix's losos-tui-wasm (the browser bundle
      // install.ts serves beside the boxes' pages). The window in Cargo.toml
      // switches the sources over by target, so one clippy run.
      return wasm("admin-ui/tui", "--all-targets");
    };
    await run("clippy-wasm", wasmClippy);
  }

  if (changed.some((l) => /^(flake\.lock|devenv\.yaml|devenv\.lock)$/.test(l))) {
    await run("pins", () => hookBun(["nix/check-pins.ts"]));
  }
  if (changed.some((l) => l === "crates.json" || /(^|\/)Cargo\.toml$/.test(l))) {
    await run("crates", () => hookBun(["nix/check-crates.ts"]));
  }
  if (changed.some((l) => /(^|\/)(Cargo\.lock|bun\.lock)$/.test(l))) {
    await run("hashes", ["python3", ".github/scripts/fix-hashes.py", "--check", "--base", base]);
  }

  if (laneOn("eval")) {
    await hookEvalChecks();
  }

  if (laneOn("ui")) {
    await run(
      "admin-ui",
      hookNix(["nix", "build", "--no-link", "-L", `${hookFlake()}#checks.x86_64-linux.losos-admin-ui`]),
    );
  }
  if (changed.some((l) => l.startsWith("handbook/"))) {
    await run("handbook", hookNix(["nix", "build", "--no-link", "-L", `${hookFlake()}#losos-handbook`]));
  }

  // The VM tests this change touches.
  let vms: string[] = [];
  const vmEnv = process.env.LOSOS_HOOKS_VM;
  if (vmEnv === "none") {
    console.log("  - VM tests: SKIPPED (LOSOS_HOOKS_VM=none)");
    addSkipped("vm");
  } else if (vmEnv === "all") {
    vms = vm.all();
  } else if (!vmEnv) {
    vms = vm.touched(changed);
    // The install check reaches past nix/tests: the installer, the disk
    // layout and the boot path are its inputs too (CI's install lane).
    if (laneOn("install") && !vms.includes("losos-iso-install")) vms.push("losos-iso-install");
  } else {
    vms = vmEnv.split(/\s+/).filter(Boolean);
  }
  if (vms.length > 0) {
    console.log(`  VM tests: ${vms.join(" ")}`);
    for (const v of vms) {
      // Without an explicit LOSOS_HOOKS_VM, a test whose derivation is the
      // merge base's boots exactly what main boots: nothing to run.
      if (!vmEnv && vm.sameAsBase(v, base)) {
        console.log(`  = vm:${v}: the same derivation as on ${shortSha(base)}, not run`);
        continue;
      }
      await run(`vm:${v}`, () => vm.run(v));
    }
  }
}
