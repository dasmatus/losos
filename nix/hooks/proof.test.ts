import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import * as path from "node:path";
import type { HookRecord } from "./records.ts";
import {
  buildProof,
  collectPreCommitEntries,
  gitCommonDir,
  proofJson,
  readPreCommitRecord,
  writePreCommitRecord,
} from "./proof.ts";
import { parseSshSigningKey, resolveSigner, signProof } from "./proof-sign.ts";

const tempDir = (prefix: string): string => mkdtempSync(path.join(tmpdir(), prefix));

const git = (cwd: string, ...args: string[]): string => {
  const p = spawnSync("git", args, { cwd, encoding: "utf8" });
  expect(p.status).toBe(0);
  return String(p.stdout ?? "").trim();
};

const initRepo = (): string => {
  const dir = tempDir("losos-proof-repo.");
  git(dir, "init", "-q");
  git(dir, "config", "user.email", "test@example.com");
  git(dir, "config", "user.name", "Test");
  return dir;
};

test("pre-commit record write and read, pruning old records", () => {
  const repo = initRepo();
  const tree = "a".repeat(40);
  const record: HookRecord = {
    name: "line-limit",
    status: "passed",
    exit: 0,
    durationMs: 12,
    outputSha256: "abc",
  };
  const when = new Date("2026-01-02T03:04:05.000Z");
  const written = writePreCommitRecord({
    root: repo,
    tree,
    records: [record],
    env: { LOSOS_HOOKS_SKIP: "hints" },
    now: when,
  });
  expect(written).toEqual({
    version: 1,
    hook: "pre-commit",
    tree,
    createdAt: "2026-01-02T03:04:05.000Z",
    env: { LOSOS_HOOKS_SKIP: "hints" },
    checks: [record],
    passed: true,
  });
  const common = gitCommonDir(repo);
  expect(readPreCommitRecord(common, tree)).toEqual(written);
  expect(readPreCommitRecord(common, "missing")).toBeNull();
  const dir = path.join(common, "losos-hooks/proofs/pre-commit");
  mkdirSync(dir, { recursive: true });
  const stale = path.join(dir, `${"b".repeat(40)}.json`);
  writeFileSync(stale, "{}\n");
  const old = new Date(Date.now() - 40 * 24 * 60 * 60 * 1000);
  utimesSync(stale, old, old);
  writePreCommitRecord({ root: repo, tree: "c".repeat(40), records: [], now: new Date() });
  expect(existsSync(stale)).toBe(false);
  rmSync(repo, { recursive: true, force: true });
});

test("buildProof is deterministic and keeps missing pre-commit records null", () => {
  const repo = initRepo();
  writeFileSync(path.join(repo, "f.txt"), "one\n");
  git(repo, "add", "f.txt");
  git(repo, "commit", "-q", "-m", "one");
  const first = git(repo, "rev-parse", "HEAD");
  writeFileSync(path.join(repo, "f.txt"), "two\n");
  git(repo, "add", "f.txt");
  git(repo, "commit", "-q", "-m", "two");
  const second = git(repo, "rev-parse", "HEAD");
  const common = gitCommonDir(repo);
  const entries = collectPreCommitEntries(repo, first, second, common);
  expect(entries.map((e) => e.commit)).toEqual([second]);
  expect(entries[0].record).toBeNull();
  const input = {
    ref: "refs/heads/main",
    sha: second,
    tree: git(repo, "rev-parse", `${second}^{tree}`),
    base: first,
    createdAt: "2026-01-02T03:04:05.000Z",
    lanes: { rust: true, full: false },
    env: { LOSOS_HOOKS_SKIP: "hints" },
    tools: { git: "git version 2", bun: "1.4.4", cargo: null, rustc: null, nix: null, python3: null },
    prePushChecks: [
      { name: "commits", status: "passed" as const, exit: 0, durationMs: 3, outputSha256: "abc" },
    ],
    preCommit: entries,
    signer: { format: "ssh" as const, key: "ssh-ed25519 AAAA", committer: "test@example.com" },
  };
  const a = proofJson(buildProof(input));
  const b = proofJson(buildProof(input));
  expect(a).toBe(b);
  expect(a.endsWith("\n")).toBe(true);
  expect(a).toContain('\n  "repo": "dasmatus/losos",\n');
  expect(a).toContain('\n    "LOSOS_HOOKS_VM": null\n');
  const parsed = JSON.parse(a);
  expect(Object.keys(parsed)).toEqual([
    "version",
    "repo",
    "ref",
    "sha",
    "tree",
    "base",
    "createdAt",
    "lanes",
    "env",
    "tools",
    "prePush",
    "preCommit",
    "signer",
  ]);
  expect(parsed.preCommit[0].record).toBeNull();
  rmSync(repo, { recursive: true, force: true });
});

test("parseSshSigningKey parses path, ~/, key:: and ssh- literal forms", () => {
  expect(parseSshSigningKey("~/.ssh/id_ed25519.pub", "/home/dev")).toEqual({
    kind: "file",
    file: "/home/dev/.ssh/id_ed25519.pub",
    agent: true,
  });
  expect(parseSshSigningKey("~/.ssh/id_ed25519", "/home/dev")).toEqual({
    kind: "file",
    file: "/home/dev/.ssh/id_ed25519",
    agent: false,
  });
  expect(parseSshSigningKey("/tmp/key.pub", "/home/dev")).toEqual({
    kind: "file",
    file: "/tmp/key.pub",
    agent: true,
  });
  expect(parseSshSigningKey("key::ssh-ed25519 AAAA comment", "/home/dev")).toEqual({
    kind: "literal",
    literal: "ssh-ed25519 AAAA comment",
    agent: true,
  });
  expect(parseSshSigningKey("ssh-ed25519 BBBB comment", "/home/dev")).toEqual({
    kind: "literal",
    literal: "ssh-ed25519 BBBB comment",
    agent: true,
  });
  expect(parseSshSigningKey("", "/home/dev")).toBeNull();
});

test("SSH proof signing verifies with ssh-keygen -Y verify", () => {
  const dir = tempDir("losos-proof-sign.");
  try {
    const keyPath = path.join(dir, "id_ed25519");
    const gen = spawnSync("ssh-keygen", ["-q", "-t", "ed25519", "-N", "", "-f", keyPath], {
      encoding: "utf8",
    });
    expect(gen.status).toBe(0);
    const pub = readFileSync(`${keyPath}.pub`, "utf8").trim().split(/\s+/).slice(0, 2).join(" ");
    const config: Record<string, string> = {
      "gpg.format": "ssh",
      "user.signingkey": keyPath,
      "user.email": "test@example.com",
      "gpg.ssh.program": "ssh-keygen",
    };
    const signer = resolveSigner({ cwd: dir, config: (k) => config[k] ?? "" });
    expect(signer?.kind).toBe("ssh");
    expect(signer?.key).toBe(pub);
    const proofDir = path.join(dir, "proof");
    mkdirSync(proofDir);
    const json = '{"version":1}\n';
    writeFileSync(path.join(proofDir, "proof.json"), json);
    signProof(proofDir, signer!);
    const sig = path.join(proofDir, "proof.sig");
    expect(existsSync(sig)).toBe(true);
    const allowed = path.join(dir, "allowed_signers");
    writeFileSync(allowed, `test ${pub}\n`);
    const verify = spawnSync(
      "ssh-keygen",
      ["-Y", "verify", "-f", allowed, "-I", "test", "-n", "losos-hook-proof", "-s", sig],
      { input: json, encoding: "utf8" },
    );
    expect(verify.status).toBe(0);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
