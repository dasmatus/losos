// Verify the signed hook proof a push uploads to refs/hook-proofs/<sha>, so
// CI can show the hooks ran and remove the proof before merge. A client-side
// proof can be forged: it is a deterrent and a visible signal, not a
// security boundary, and this check is not required.

import { existsSync, readFileSync } from "node:fs";
import * as path from "node:path";
import { type ProofCheck, emitSummary, renderSummary } from "./hook-proof-format";
import { type FetchJson, verifyProofSignature } from "./hook-proof-sig";

export type { ProofCheck };

declare global {
  interface ImportMeta {
    readonly main: boolean;
  }
}

export type HookRecord = { name: string; status: string };
export type PreCommitRecord = { tree: string; passed: boolean };
export type PreCommitEntry = { commit: string; tree: string; record: PreCommitRecord | null };
export type Signer = { format: string; key: string | null };
export type Proof = {
  version: number;
  repo: string;
  sha: string;
  tree: string;
  base: string;
  prePush: { checks: HookRecord[] };
  preCommit: PreCommitEntry[];
  signer: Signer;
};

export type VerifyOptions = {
  dir: string;
  sha: string;
  tree: string;
  base: string;
  login: string;
  repo: string;
  token?: string | null;
  fetchJson?: FetchJson;
  timeoutMs?: number;
};

export type VerifyResult = {
  ok: boolean;
  checks: ProofCheck[];
  warnings: string[];
  proofText: string | null;
};

enum Command {
  Verify = "verify",
}

const missingProof = (sha: string): string =>
  `no hook proof for ${sha}: pushed with --no-verify, without the hooks installed, or by a cloud agent`;

function result(name: string, ok: boolean, detail: string): ProofCheck {
  return { name, ok, detail };
}

function prePushCheck(checks: HookRecord[]): ProofCheck {
  const bad = checks.filter((check) => check.status !== "passed" && check.status !== "cached");
  if (bad.length === 0) return result("pre-push checks", true, `all ${checks.length} checks passed or cached`);
  const failed = bad.filter((check) => check.status === "failed").map((check) => check.name);
  const skipped = bad.filter((check) => check.status === "skipped").map((check) => check.name);
  const other = bad
    .filter((check) => check.status !== "failed" && check.status !== "skipped")
    .map((check) => `${check.name} (${check.status})`);
  const parts: string[] = [];
  if (failed.length > 0) parts.push(`failed: ${failed.join(", ")}`);
  if (skipped.length > 0) parts.push(`skipped: ${skipped.join(", ")} (LOSOS_HOOKS_SKIP)`);
  if (other.length > 0) parts.push(`not run: ${other.join(", ")}`);
  return result("pre-push checks", false, parts.join("; "));
}

function preCommitCheck(entries: PreCommitEntry[], warnings: string[]): ProofCheck {
  if (entries.length === 0) return result("pre-commit records", true, "no commits to check");
  const missing = entries.filter((entry) => entry.record === null);
  const wrong = entries.filter(
    (entry) => entry.record !== null && (entry.record.tree !== entry.tree || entry.record.passed !== true),
  );
  for (const entry of missing) warnings.push(`no pre-commit record for ${entry.commit} (tree ${entry.tree})`);
  for (const entry of wrong) {
    warnings.push(`pre-commit record for ${entry.commit} does not match its tree or did not pass`);
  }
  if (missing.length === 0 && wrong.length === 0) {
    return result("pre-commit records", true, `all ${entries.length} commits have a matching record`);
  }
  const parts: string[] = [];
  if (missing.length > 0) parts.push(`no record: ${missing.map((entry) => entry.commit).join(", ")}`);
  if (wrong.length > 0) parts.push(`mismatched or failed: ${wrong.map((entry) => entry.commit).join(", ")}`);
  return result("pre-commit records", false, parts.join("; "));
}

async function signatureCheck(proof: Proof, options: VerifyOptions): Promise<ProofCheck> {
  const signer = proof.signer;
  if (!signer) return result("signature", false, "proof has no signer");
  const format = signer.format ?? "";
  if (format === "unsigned") {
    return result("signature", false, "proof is unsigned (LOSOS_HOOKS_PROOF_UNSIGNED)");
  }
  if (format !== "ssh" && format !== "openpgp") {
    return result("signature", false, `unknown signer format: ${format || "missing"}`);
  }
  const signature = await verifyProofSignature({
    dir: options.dir,
    format,
    key: signer.key,
    login: options.login,
    token: options.token ?? null,
    fetchJson: options.fetchJson,
    timeoutMs: options.timeoutMs,
  });
  return result("signature", signature.ok, signature.detail);
}

export async function verifyProof(options: VerifyOptions): Promise<VerifyResult> {
  const proofPath = path.join(options.dir, "proof.json");
  if (!existsSync(proofPath)) {
    const check = result("proof present", false, missingProof(options.sha));
    return { ok: false, checks: [check], warnings: [], proofText: null };
  }
  const proofText = readFileSync(proofPath, "utf8");
  let proof: Proof;
  try {
    proof = JSON.parse(proofText) as Proof;
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    return { ok: false, checks: [result("proof.json", false, `cannot parse proof.json: ${detail}`)], warnings: [], proofText };
  }
  const warnings: string[] = [];
  const checks: ProofCheck[] = [
    result("proof present", true, "proof.json found"),
    result("version", proof.version === 1, `version ${String(proof.version)}, expected 1`),
    result("repo", proof.repo === options.repo, `repo ${String(proof.repo)}, expected ${options.repo}`),
    result("head sha", proof.sha === options.sha, `sha ${String(proof.sha)}, expected ${options.sha}`),
    result("head tree", proof.tree === options.tree, `tree ${String(proof.tree)}, expected ${options.tree}`),
    prePushCheck(proof.prePush?.checks ?? []),
    preCommitCheck(proof.preCommit ?? [], warnings),
    await signatureCheck(proof, options),
  ];
  return { ok: checks.every((check) => check.ok), checks, warnings, proofText };
}

function parseFlags(args: string[]): { command: string; flags: Record<string, string> } {
  const [command = "", ...rest] = args;
  const flags: Record<string, string> = {};
  for (let i = 0; i < rest.length; i += 1) {
    const arg = rest[i] ?? "";
    if (!arg.startsWith("--")) continue;
    const value = rest[i + 1];
    if (value === undefined || value.startsWith("--")) continue;
    flags[arg.slice(2)] = value;
    i += 1;
  }
  return { command, flags };
}

function required(flags: Record<string, string>, name: string): string {
  const value = flags[name];
  if (value === undefined || value === "") throw new Error(`--${name} is required`);
  return value;
}

async function main(): Promise<void> {
  const { command, flags } = parseFlags(Bun.argv.slice(2));
  if (command !== Command.Verify) {
    throw new Error(
      "usage: bun hook-proof.ts verify --dir DIR --sha SHA --tree TREE --base BASE --login LOGIN --repo OWNER/NAME",
    );
  }
  const options: VerifyOptions = {
    dir: required(flags, "dir"),
    sha: required(flags, "sha"),
    tree: required(flags, "tree"),
    base: required(flags, "base"),
    login: required(flags, "login"),
    repo: required(flags, "repo"),
    token: process.env.GITHUB_TOKEN ?? null,
  };
  const verified = await verifyProof(options);
  emitSummary(renderSummary(verified.checks, verified.warnings, verified.proofText));
  process.exit(verified.ok ? 0 : 1);
}

if (import.meta.main) {
  main().catch((error: unknown) => {
    console.error(`hook-proof: ${error instanceof Error ? error.message : String(error)}`);
    process.exit(1);
  });
}
