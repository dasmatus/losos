import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import * as path from "node:path";
import { type Proof, type ProofCheck, verifyProof } from "./hook-proof";

const sha = "a".repeat(40);
const tree = "b".repeat(40);
const base = "c".repeat(40);
const repo = "dasmatus/losos";

const tempDir = (): string => mkdtempSync(path.join(tmpdir(), "losos-hook-proof-test."));

function proof(overrides: Partial<Proof> = {}): Proof {
  const commit = "d".repeat(40);
  const commitTree = "e".repeat(40);
  return {
    version: 1,
    repo,
    sha,
    tree,
    base,
    prePush: { checks: [{ name: "commits", status: "passed" }] },
    preCommit: [{ commit, tree: commitTree, record: { tree: commitTree, passed: true } }],
    signer: { format: "unsigned", key: null },
    ...overrides,
  };
}

function write(dir: string, value: Proof): void {
  writeFileSync(path.join(dir, "proof.json"), `${JSON.stringify(value, null, 2)}\n`);
}

async function verify(dir: string): Promise<{ ok: boolean; checks: ProofCheck[]; warnings: string[] }> {
  return verifyProof({ dir, sha, tree, base, login: "dev", repo });
}

const named = (checks: ProofCheck[], name: string): ProofCheck => checks.find((check) => check.name === name)!;

test("a missing proof names the likely reason", async () => {
  const dir = tempDir();
  try {
    const result = await verify(dir);
    expect(result.ok).toBe(false);
    const check = named(result.checks, "proof present");
    expect(check.ok).toBe(false);
    expect(check.detail).toContain(`no hook proof for ${sha}`);
    expect(check.detail).toContain("--no-verify");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a head sha or tree that does not match fails", async () => {
  const dir = tempDir();
  try {
    write(dir, proof({ sha: "0".repeat(40), tree: "1".repeat(40) }));
    const result = await verify(dir);
    expect(named(result.checks, "head sha").ok).toBe(false);
    expect(named(result.checks, "head tree").ok).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a skipped check fails and names LOSOS_HOOKS_SKIP", async () => {
  const dir = tempDir();
  try {
    write(dir, proof({ prePush: { checks: [{ name: "vm:cloud", status: "skipped" }] } }));
    const result = await verify(dir);
    const check = named(result.checks, "pre-push checks");
    expect(check.ok).toBe(false);
    expect(check.detail).toContain("vm:cloud");
    expect(check.detail).toContain("LOSOS_HOOKS_SKIP");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a commit without a pre-commit record fails and is warned about", async () => {
  const dir = tempDir();
  try {
    const commit = "f".repeat(40);
    write(dir, proof({ preCommit: [{ commit, tree: "e".repeat(40), record: null }] }));
    const result = await verify(dir);
    expect(named(result.checks, "pre-commit records").ok).toBe(false);
    expect(result.warnings.some((warning) => warning.includes(commit))).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("an unsigned proof fails with the escape-hatch name", async () => {
  const dir = tempDir();
  try {
    write(dir, proof());
    const result = await verify(dir);
    const check = named(result.checks, "signature");
    expect(check.ok).toBe(false);
    expect(check.detail).toBe("proof is unsigned (LOSOS_HOOKS_PROOF_UNSIGNED)");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
