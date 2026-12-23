// The proof records: a pre-commit snapshot keyed by the staged tree, and the
// proof.json a push carries to refs/hook-proofs/<sha>.

import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import * as path from "node:path";
import type { HookRecord } from "./records.ts";
import type { SignerRecord } from "./proof-sign.ts";

export type PreCommitRecord = {
  version: 1;
  hook: "pre-commit";
  tree: string;
  createdAt: string;
  env: { LOSOS_HOOKS_SKIP: string | null };
  checks: HookRecord[];
  passed: true;
};

export type PreCommitEntry = { commit: string; tree: string; record: PreCommitRecord | null };
export type ProofTools = {
  git: string | null;
  bun: string | null;
  cargo: string | null;
  rustc: string | null;
  nix: string | null;
  python3: string | null;
};

export type Proof = {
  version: 1;
  repo: "dasmatus/losos";
  ref: string;
  sha: string;
  tree: string;
  base: string;
  createdAt: string;
  lanes: Record<string, boolean>;
  env: { LOSOS_HOOKS_SKIP: string | null; LOSOS_HOOKS_VM: string | null };
  tools: ProofTools;
  prePush: { checks: HookRecord[] };
  preCommit: PreCommitEntry[];
  signer: SignerRecord;
};

export type ProofInput = {
  ref: string;
  sha: string;
  tree: string;
  base: string;
  createdAt?: string;
  lanes: Record<string, boolean>;
  env?: NodeJS.ProcessEnv;
  tools?: ProofTools;
  prePushChecks: HookRecord[];
  preCommit: PreCommitEntry[];
  signer: SignerRecord;
};

export function runGit(root: string, args: string[]): string {
  const p = spawnSync("git", args, { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  if (p.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${String(p.stderr ?? "").trim()}`);
  return String(p.stdout ?? "").trim();
}

/** The repository's common git directory, shared by all its worktrees. */
export function gitCommonDir(root: string): string {
  return path.resolve(root, runGit(root, ["rev-parse", "--git-common-dir"]));
}

const preCommitDir = (commonDir: string): string =>
  path.join(commonDir, "losos-hooks/proofs/pre-commit");

function prunePreCommit(commonDir: string, nowMs: number): void {
  const dir = preCommitDir(commonDir);
  const cutoff = nowMs - 30 * 24 * 60 * 60 * 1000;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (!entry.isFile()) continue;
    const file = path.join(dir, entry.name);
    try {
      if (statSync(file).mtimeMs < cutoff) rmSync(file, { force: true });
    } catch {
      // gone already
    }
  }
}

/** Write the pre-commit record for the staged tree and prune old ones. */
export function writePreCommitRecord(opts: {
  root: string;
  tree?: string;
  records: HookRecord[];
  env?: NodeJS.ProcessEnv;
  now?: Date;
}): PreCommitRecord {
  const commonDir = gitCommonDir(opts.root);
  const tree = opts.tree ?? runGit(opts.root, ["write-tree"]);
  const when = opts.now ?? new Date();
  const env = opts.env ?? process.env;
  const record: PreCommitRecord = {
    version: 1,
    hook: "pre-commit",
    tree,
    createdAt: when.toISOString(),
    env: { LOSOS_HOOKS_SKIP: env.LOSOS_HOOKS_SKIP ?? null },
    checks: opts.records.map((r) => ({ ...r })),
    passed: true,
  };
  const dir = preCommitDir(commonDir);
  mkdirSync(dir, { recursive: true });
  writeFileSync(path.join(dir, `${tree}.json`), `${JSON.stringify(record, null, 2)}\n`);
  prunePreCommit(commonDir, when.getTime());
  return record;
}

/** Read the pre-commit record for a tree, or null when there is none. */
export function readPreCommitRecord(commonDir: string, tree: string): PreCommitRecord | null {
  const file = path.join(preCommitDir(commonDir), `${tree}.json`);
  if (!existsSync(file)) return null;
  try {
    return JSON.parse(readFileSync(file, "utf8")) as PreCommitRecord;
  } catch {
    return null;
  }
}

function toolVersion(tool: string): string | null {
  const p = spawnSync(tool, ["--version"], {
    encoding: "utf8",
    timeout: 5000,
    stdio: ["ignore", "pipe", "pipe"],
  });
  if (p.status !== 0) return null;
  const first = String(p.stdout ?? "").split(/\r?\n/)[0]?.trim() ?? "";
  return first || null;
}

/** First line of `<tool> --version` for each tool, or null when absent. */
export function toolVersions(): ProofTools {
  return {
    git: toolVersion("git"),
    bun: toolVersion("bun"),
    cargo: toolVersion("cargo"),
    rustc: toolVersion("rustc"),
    nix: toolVersion("nix"),
    python3: toolVersion("python3"),
  };
}

/** Every non-merge commit in base..sha, oldest first, with its record. */
export function collectPreCommitEntries(
  root: string,
  base: string,
  sha: string,
  commonDir: string = gitCommonDir(root),
): PreCommitEntry[] {
  const commits = runGit(root, ["rev-list", "--reverse", "--no-merges", `${base}..${sha}`])
    .split("\n")
    .filter(Boolean);
  return commits.map((commit) => {
    const tree = runGit(root, ["rev-parse", `${commit}^{tree}`]);
    return { commit, tree, record: readPreCommitRecord(commonDir, tree) };
  });
}

/** Build the proof object with the documented stable key order. */
export function buildProof(input: ProofInput): Proof {
  const env = input.env ?? process.env;
  return {
    version: 1,
    repo: "dasmatus/losos",
    ref: input.ref,
    sha: input.sha,
    tree: input.tree,
    base: input.base,
    createdAt: input.createdAt ?? new Date().toISOString(),
    lanes: { ...input.lanes },
    env: {
      LOSOS_HOOKS_SKIP: env.LOSOS_HOOKS_SKIP ?? null,
      LOSOS_HOOKS_VM: env.LOSOS_HOOKS_VM ?? null,
    },
    tools: input.tools ?? toolVersions(),
    prePush: { checks: input.prePushChecks.map((c) => ({ ...c })) },
    preCommit: input.preCommit.map((e) => ({ ...e })),
    signer: { ...input.signer },
  };
}

/** The exact proof.json bytes: two-space JSON with a trailing newline. */
export function proofJson(proof: Proof): string {
  return `${JSON.stringify(proof, null, 2)}\n`;
}
