// pre-push's cheap, diff-aware checks, run together: the commit-message
// rules, the scratch-proof guard, and the matcher and handbook suites.

import { existsSync } from "node:fs";
import * as path from "node:path";
import { attributionLine, conventionalSubject } from "./messages.ts";
import { logLine, spawnForCheck } from "./spawn.ts";
import { hookGit, hookRoot } from "./state.ts";

// `commits`: every non-merge commit in base..localSha. Conventional-commit
// subjects (`type(scope): …`, `type!: …`, or `Revert "…"`), and no
// attribution or session lines (attributionLine) outside `#` comments in
// the message. Merge commits are skipped. Each offending commit prints
// its short sha + subject. CI mirrors Conventional Commits + history-scrub.
export const checkCommits = async (base: string, localSha: string): Promise<number> => {
  const shas = hookGit(["rev-list", "--no-merges", `${base}..${localSha}`])
    .split("\n")
    .filter(Boolean);
  let offending = 0;
  for (const sha of shas) {
    const short = hookGit(["rev-parse", "--short", sha]);
    const subject = hookGit(["log", "-1", "--format=%s", sha]);
    const message = hookGit(["log", "-1", "--format=%B", sha]);
    const problems: string[] = [];
    if (!conventionalSubject.test(subject) && !subject.startsWith('Revert "'))
      problems.push('subject is not a conventional commit ("type(scope): …") nor Revert "…"');
    for (const line of message.split("\n")) {
      if (line.startsWith("#")) continue;
      if (attributionLine.test(line)) problems.push(`attribution line: ${line}`);
    }
    if (problems.length === 0) continue;
    offending++;
    for (const problem of problems) logLine(`${short} ${subject}: ${problem}`);
  }
  return offending === 0 ? 0 : 1;
};

// `hook-proofs-guard`: the pushed tree carries no scratch hook proofs
// under .github/hook-proofs/. (Proofs are pushed to refs/hook-proofs/,
// which pre-push skips; nothing under .github/hook-proofs/ is checked in.)
export const checkHookProofsGuard = async (localSha: string): Promise<number> => {
  const pushed = hookGit(["ls-tree", "-r", "--name-only", localSha])
    .split("\n")
    .filter(Boolean);
  const offending = pushed.filter(
    (p) => p === ".github/hook-proofs" || p.startsWith(".github/hook-proofs/"),
  );
  for (const p of offending) logLine(`pushed tree contains ${p}; remove it (nothing under .github/hook-proofs/ is checked in)`);
  return offending.length === 0 ? 0 : 1;
};

// `labeler`: the matcher tests. CI mirrors label.yml's check step.
export const checkLabeler = async (): Promise<number> =>
  spawnForCheck(["bun", "test"], { cwd: path.join(hookRoot(), ".github/labeler") });

// `pr-issue-link`: the matcher tests. CI mirrors pr-issue-link.yml.
export const checkPrIssueLink = async (): Promise<number> =>
  spawnForCheck(["bun", "test", "pr-issue-link.test.ts"], { cwd: path.join(hookRoot(), ".github/scripts") });

// `hook-proof-test`: the hook-proof verifier and its tests. CI mirrors
// hook-proof.yml's verifier.
export const checkHookProof = async (): Promise<number> => {
  if (
    (await spawnForCheck(["bun", "test", "hook-proof"], { cwd: path.join(hookRoot(), ".github/scripts") })) !== 0
  ) {
    return 1;
  }
  return spawnForCheck(["bun", "test", "nix/hooks/proof.test.ts", "nix/hooks/proof-github.test.ts"], {
    cwd: hookRoot(),
  });
};

export const hookProofTriggers = [".github/workflows/hook-proof.yml"];

export const touchesHookProof = (changed: string[]): boolean =>
  changed.some(
    (file) =>
      /^\.github\/scripts\/hook-proof.*\.ts$/.test(file) ||
      file.startsWith("nix/hooks/") ||
      hookProofTriggers.includes(file),
  );

// `bots`: the Python tests of .github/scripts. CI mirrors ci.yml's bots job.
export const checkBots = async (): Promise<number> =>
  spawnForCheck(["python3", "-m", "unittest", "discover", "-s", ".github/scripts", "-p", "test_*.py", "-v"], { cwd: hookRoot() });

// `handbook-check`: check in handbook/ (links + braces); install when
// handbook/node_modules is missing. CI mirrors handbook.yml's build job.
export const checkHandbook = async (): Promise<number> => {
  const dir = path.join(hookRoot(), "handbook");
  const bun = (args: string[]): Promise<number> => spawnForCheck(["bun", ...args], { cwd: dir });
  if (!existsSync(path.join(dir, "node_modules"))) {
    if ((await bun(["install", "--frozen-lockfile", "--ignore-scripts"])) !== 0) return 1;
  }
  return bun(["run", "check"]);
};

export const prIssueLinkTriggers = [
  ".github/scripts/pr-issue-link.ts",
  ".github/scripts/pr-issue-link.test.ts",
  ".github/workflows/pr-issue-link.yml",
];

export const botsTriggers = [
  ".github/scripts/channels.py",
  ".github/scripts/test_channels.py",
  ".github/scripts/package_versions.py",
  ".github/scripts/test_package_versions.py",
  ".github/workflows/channels.yml",
  ".github/workflows/ci.yml",
];
