// The checkout a hook runs in, the git tree it checks, and the flake path
// for that checkout. pre-push re-points the root at a temporary worktree.

import * as path from "node:path";
import { spawnSync } from "bun";

/** Run git and return its trimmed stdout; exits on failure unless allowFail. */
export function hookGit(
  args: string[],
  opts: { cwd?: string; allowFail?: boolean } = {},
): string {
  const p = spawnSync(["git", ...args], { cwd: opts.cwd });
  if (p.exitCode !== 0 && !opts.allowFail) {
    console.error(`git ${args.join(" ")} failed: ${(p.stderr?.toString() ?? "").trim()}`);
    process.exit(1);
  }
  return (p.stdout?.toString() ?? "").trim();
}

/** Whether git exits zero for these arguments. */
export function hookGitQuiet(args: string[], opts: { cwd?: string } = {}): boolean {
  return spawnSync(["git", ...args], { cwd: opts.cwd }).exitCode === 0;
}

const hookCommonDir = path.resolve(hookGit(["rev-parse", "--git-common-dir"]));
export const hookLogsBase = path.join(hookCommonDir, "losos-hooks/logs");
export const hookPassedBase = path.join(hookCommonDir, "losos-hooks/passed");

let hookRootDir = hookGit(["rev-parse", "--show-toplevel"]);

/** The checkout the hook runs in. */
export function hookRoot(): string {
  return hookRootDir;
}

/** Point the hook at another checkout (pre-push's temporary worktree). */
export function setHookRoot(dir: string): void {
  hookRootDir = dir;
}

let hookTreeId = "";

/** Check the passed-marks of this tree (a git tree id). */
export function setHookTree(tree: string): void {
  hookTreeId = tree;
}

/** The tree whose passed-marks count, or "" when a hook checks no single tree. */
export function currentHookTree(): string {
  return hookTreeId;
}

/** The flake of the tree being checked, or of the checkout given. A shallow
 *  clone, and a worktree of one, evaluates only with ?shallow=1. */
export function hookFlake(dir: string = hookRootDir): string {
  const shallow =
    spawnSync(["git", "-C", dir, "rev-parse", "--is-shallow-repository"])
      .stdout?.toString().trim() === "true";
  return `git+file://${dir}${shallow ? "?shallow=1" : ""}`;
}
