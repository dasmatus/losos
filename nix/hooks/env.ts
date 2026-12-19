// git exports its repository to its hooks: GIT_DIR (in a linked worktree)
// and GIT_INDEX_FILE (in pre-commit). The hook's own git calls want them; a
// check must not see them. A test that makes a repository of its own would
// otherwise commit into, and reconfigure, the repository being checked.

export const hookGitEnv = [
  "GIT_DIR",
  "GIT_WORK_TREE",
  "GIT_INDEX_FILE",
  "GIT_COMMON_DIR",
  "GIT_PREFIX",
  "GIT_OBJECT_DIRECTORY",
  "GIT_ALTERNATE_OBJECT_DIRECTORIES",
  "GIT_NAMESPACE",
];

/** Drop the repository variables git exported to this hook, for good. */
export function unexportGit(): void {
  for (const k of hookGitEnv) delete process.env[k];
}

/** A copy of the environment without git's repository variables. */
export function envWithoutGit(): NodeJS.ProcessEnv {
  const env = { ...process.env };
  for (const k of hookGitEnv) delete env[k];
  return env;
}
