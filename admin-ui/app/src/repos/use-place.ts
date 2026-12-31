import * as React from "react";
import type { File, Repo } from "./api";
import type { Place } from "./markdown-place";

/** Where `file` stands in `repo`, read at the branch `at`. */
export function usePlace(repo: Repo, file: File | null, at: string): Place | undefined {
  const { name, owner: { login: owner } } = repo;
  const { commit, path } = file ?? {};
  return React.useMemo(
    () => (commit === undefined || path === undefined ? undefined : { owner, repo: name, commit, at, path }),
    [owner, name, commit, at, path],
  );
}
