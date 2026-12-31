import type { Repo } from "../api";
import { gp } from "../paths";

/* Where a commit's page is, and what leads back from it. The branch it was
 * opened from rides in `?ref=`; without one it is the default branch. */

type Place = Pick<Repo, "name" | "default_branch"> & { owner: { login: string } };

function at(repo: Place, page: string, branch: string): string {
  const from = branch === "" || branch === repo.default_branch ? "" : `?ref=${encodeURIComponent(branch)}`;
  return gp(`/${repo.owner.login}/${repo.name}/${page}${from}`);
}

export function commitAddress(repo: Place, sha: string, branch: string): string {
  return at(repo, `commits/${sha}`, branch);
}

/** The history of `branch`. */
export function commitsAddress(repo: Place, branch: string): string {
  return at(repo, "commits", branch);
}

/** The repository's files as they were at a commit. */
export function filesAddress(repo: Place, sha: string): string {
  return at(repo, "tree/", sha);
}
