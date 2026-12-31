import * as code from "@/graph/repos/code";
import type { Commit } from "../api";
import type { FileDiff } from "../diff/file";

/* One commit with its changes, and taking a branch back to it
 * (backend/src/forge/commits.rs). */

/** The branch the commit was opened from, when it holds the commit. */
export interface BranchSince {
  name: string;
  sha: string;
  /** How many commits the branch has after this one. */
  ahead_by: number;
}

export interface CommitPage extends Commit {
  parents: string[];
  files: FileDiff[];
  branch: BranchSince | null;
}

export function readCommit(owner: string, repo: string, sha: string, ref: string): Promise<CommitPage> {
  return code.commit<CommitPage>({ owner, repo, sha, ref: ref || undefined });
}

/** A new commit that puts the files of `branch` back to how they were at `sha`. */
export function goBackTo(owner: string, repo: string, sha: string, branch: BranchSince): Promise<Commit> {
  return code.commitRestore<Commit>({ owner, repo, sha, input: { branch: branch.name, head_commit_id: branch.sha } });
}
