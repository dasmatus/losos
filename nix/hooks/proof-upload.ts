// Saving a copy of a hook proof and uploading it as a parentless commit to
// refs/hook-proofs/<sha>, never touching the branch being pushed.

import { mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import * as path from "node:path";
import { signProof, type ResolvedSigner, type SignerOptions } from "./proof-sign.ts";

type GitOpts = { input?: string; cwd?: string };

function runGit(args: string[], opts: GitOpts = {}): string {
  const p = spawnSync("git", args, {
    cwd: opts.cwd,
    input: opts.input,
    encoding: "utf8",
    stdio: [opts.input !== undefined ? "pipe" : "ignore", "pipe", "pipe"],
  });
  if (p.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${String(p.stderr ?? "").trim()}`);
  return String(p.stdout ?? "").trim();
}

function createProofTree(dir: string, signed: boolean, cwd?: string): string {
  const lines = [`100644 blob ${runGit(["hash-object", "-w", path.join(dir, "proof.json")], { cwd })}\tproof.json`];
  if (signed) {
    lines.push(`100644 blob ${runGit(["hash-object", "-w", path.join(dir, "proof.sig")], { cwd })}\tproof.sig`);
  }
  return runGit(["mktree"], { input: `${lines.join("\n")}\n`, cwd });
}

/** Upload the saved proof as refs/hook-proofs/<sha>; returns the commit. */
export function uploadProof(opts: {
  dir: string;
  sha: string;
  remote: string;
  signed: boolean;
  cwd?: string;
}): string {
  const tree = createProofTree(opts.dir, opts.signed, opts.cwd);
  const commit = runGit(["commit-tree", tree, "-m", `hook proof for ${opts.sha}`], { cwd: opts.cwd });
  // --no-verify only prevents this push from invoking our own pre-push hook again.
  runGit(
    ["push", "--no-verify", "--force", "--quiet", opts.remote, `${commit}:refs/hook-proofs/${opts.sha}`],
    { cwd: opts.cwd },
  );
  return commit;
}

/** Save, sign and upload a proof; a failure warns and never fails the push. */
export function publishProof(opts: {
  commonDir: string;
  sha: string;
  remote: string;
  json: string;
  signer: ResolvedSigner;
  cwd?: string;
  signOptions?: SignerOptions;
}): void {
  try {
    const dir = path.join(opts.commonDir, "losos-hooks/proofs/pre-push", opts.sha);
    mkdirSync(dir, { recursive: true });
    writeFileSync(path.join(dir, "proof.json"), opts.json);
    signProof(dir, opts.signer, opts.signOptions);
    uploadProof({
      dir,
      sha: opts.sha,
      remote: opts.remote,
      signed: opts.signer.kind !== "unsigned",
      cwd: opts.cwd,
    });
    console.log(`  proof uploaded to refs/hook-proofs/${opts.sha}`);
  } catch (e) {
    const reason = e instanceof Error ? e.message : String(e);
    console.error(`pre-push: WARNING: the proof was not uploaded; CI will flag this pull request (${reason})`);
  }
}
