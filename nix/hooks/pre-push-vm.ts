// pre-push's VM tests: which ones the change touches, whether a touched one
// would boot exactly what main boots, and how to run one.

import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { spawnSync } from "node:child_process";
import * as path from "node:path";
import { captureForCheck, logLine, spawnForCheck } from "./spawn.ts";
import { hookFlake } from "./state.ts";
import { hookLogdir } from "./summary.ts";

// A subprocess whose stdout is only inspected, not shown.
const nixEvalQuiet = (ref: string): string | null => {
  const p = spawnSync("nix", ["eval", "--raw", ref], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "ignore"],
  });
  return p.status === 0 ? (p.stdout ?? "").trim() : null;
};

export type VmHelpers = {
  all: () => string[];
  touched: (changed: string[]) => string[];
  sameAsBase: (check: string, base: string) => boolean;
  run: (check: string) => Promise<number>;
};

/** Build the VM helpers. `cleanup` registers the worktrees to remove at the
 *  end; `gitQuiet` is the caller's silent git probe. */
export function vmHelpers(opts: {
  cleanup: (fn: () => void) => void;
  gitQuiet: (args: string[]) => boolean;
}): VmHelpers {
  // Every VM test the flake exports.
  const all = (): string[] =>
    (readFileSync("flake.nix", "utf8").match(/losos-[a-z0-9-]+ = import \.\/nix\/tests\/[^ ]+\.nix/g) ?? []).map(
      (m) => m.split(" ")[0],
    );

  // The VM tests this change touches: a test file that changed itself, and
  // every test file that names a changed file.
  const touched = (changed: string[]): string[] => {
    const hit = new Set<string>();
    const tests = existsSync("nix/tests")
      ? readdirSync("nix/tests").filter((f) => f.endsWith(".nix")).map((f) => `nix/tests/${f}`)
      : [];
    for (const f of changed) {
      if (!f.startsWith("nix/tests/")) continue;
      // The test file itself, and every test file that names this one.
      if (f.endsWith(".nix")) hit.add(f);
      const baseName = f.slice("nix/tests/".length).split("/")[0];
      for (const t of tests) {
        if (t === f) continue;
        try {
          if (readFileSync(t, "utf8").includes(`./${baseName}`)) hit.add(t);
        } catch {
          // unreadable is unnamed
        }
      }
    }
    const names = new Set<string>();
    const flake = readFileSync("flake.nix", "utf8");
    for (const t of hit) {
      const escaped = t.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      for (const m of flake.match(new RegExp(`losos-[a-z0-9-]+ = import \\./${escaped} `, "g")) ?? [])
        names.add(m.split(" ")[0]);
    }
    return [...names].sort();
  };

  // A touched test whose derivation is the same as on the merge base (a
  // change that only reformats it) is not run: it would boot exactly what
  // main boots. The base is checked out once, on first use.
  let baseDir = "";
  const sameAsBase = (check: string, base: string): boolean => {
    if (!baseDir) {
      baseDir = mkdtempSync(path.join(process.env.TMPDIR ?? "/tmp", "losos-pre-push-base."));
      if (!opts.gitQuiet(["worktree", "add", "-q", "--detach", baseDir, base])) return false;
      opts.cleanup(() => {
        rmSync(baseDir, { recursive: true, force: true });
        spawnSync("git", ["worktree", "remove", "--force", baseDir], { stdio: "ignore" });
      });
    }
    const here = nixEvalQuiet(`${hookFlake()}#checks.x86_64-linux.${check}.drvPath`);
    const there = nixEvalQuiet(`${hookFlake(baseDir)}#checks.x86_64-linux.${check}.drvPath`);
    return here !== null && here === there;
  };

  const run = async (check: string): Promise<number> => {
    const out = path.join(hookLogdir(), check);
    if (existsSync("/dev/kvm") || nixEvalQuiet(`${hookFlake()}#checks.x86_64-linux.${check}.driver.drvPath`) === null) {
      // With KVM, or a check that boots no VM (invariants, options-doc).
      return spawnForCheck([
        "nix",
        "build",
        "-L",
        "--out-link",
        path.join(out, "result"),
        `${hookFlake()}#checks.x86_64-linux.${check}`,
      ]);
    }
    logLine("no /dev/kvm: the test driver under TCG");
    const built = await captureForCheck([
      "nix",
      "build",
      "--no-link",
      "--print-out-paths",
      `${hookFlake()}#checks.x86_64-linux.${check}.driver`,
    ]);
    if (!built) return 1;
    const driver = built.stdout.trim();
    mkdirSync(path.join(out, "output"), { recursive: true });
    return spawnForCheck([`${driver}/bin/nixos-test-driver`, "--no-interactive", "-o", path.join(out, "output")], {
      cwd: out,
    });
  };

  return { all, touched, sameAsBase, run };
}
