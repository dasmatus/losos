// What a change written by OpenCode may hold. CI runs a branch of this
// repository with the repository's secrets in reach, and the gates judge the
// change, so it may not touch the workflows, the gates, their baselines or
// the instructions agents read. Those stay a person's work.
//
//   bun .github/scripts/opencode/patch-guard.ts DIRECTORY
//
// Reads the staged change of the checkout in DIRECTORY; prints each problem
// and exits 1 when there is one.

enum Limit {
  Files = 25,
  Lines = 800,
}

type Entry = { readonly mode: string; readonly status: string; readonly path: string };

export class PatchGuard {
  private static readonly closed = [
    /^\.github\//,
    /(^|\/)\.(claude|git|opencode)(\/|$)/,
    /(^|\/)(CLAUDE|AGENTS)\.md$/,
    /(^|\/)(opencode\.jsonc?|bunfig\.toml|\.gitattributes|\.gitmodules|\.envrc)$/,
    /^nix\/(hooks|keys|rule-debt|code-rules|versions|gray-text|ai-prompts)\//,
    /^nix\/(check-[^/]*|crates|version|line-limit|cargo-rules|code-rules|gray-text|tree-rules)\.(ts|json|nix)$/,
    /^docs\/provisioning\//,
    /(^|\/)(release-key\.pem|operators\.json)$/,
    /(^|\/)(Cargo|bun|flake|devenv|foundry)\.lock$/,
  ];

  private static entries(raw: string): Entry[] {
    const fields = raw.split("\0").filter((field) => field !== "");
    const found: Entry[] = [];
    for (let at = 0; at + 1 < fields.length; at += 2) {
      const [, mode = "", , , status = ""] = (fields[at] ?? "").split(" ");
      found.push({ mode, status, path: fields[at + 1] ?? "" });
    }
    return found;
  }

  private static ofEntry({ mode, status, path }: Entry): string[] {
    const problems: string[] = [];
    if (PatchGuard.closed.some((pattern) => pattern.test(path))) problems.push(`${path} is not OpenCode's to change`);
    if (status !== "D" && mode !== "100644" && mode !== "100755") problems.push(`${path} is not a plain file (${mode})`);
    if (status === "D" && /test/i.test(path)) problems.push(`${path} is a test and may not be deleted`);
    return problems;
  }

  /** Problems in `git diff --raw -z --no-renames` and `--numstat -z` output. */
  static problems(raw: string, counts: string): string[] {
    const entries = PatchGuard.entries(raw);
    const rows = counts.split("\0").filter((row) => row !== "").map((row) => row.split("\t"));
    const lines = rows.reduce((sum, [added, removed]) => sum + (Number(added) || 0) + (Number(removed) || 0), 0);
    const problems = entries.flatMap((entry) => PatchGuard.ofEntry(entry));
    problems.push(...rows.filter(([added]) => added === "-").map(([, , path]) => `${path} is a binary file`));
    if (entries.length > Limit.Files) problems.push(`${entries.length} files changed, at most ${Limit.Files} may`);
    if (lines > Limit.Lines) problems.push(`${lines} lines changed, at most ${Limit.Lines} may`);
    return problems;
  }

  /** No SSH server on a box or the installer. A newer `ssh` client is fine. */
  static sshIn(patch: string): string[] {
    const added = patch.split("\n").filter((line) => line.startsWith("+") && /services\.openssh(?!\.package)|\bsshd\b|authorizedKeys/i.test(line));
    return added.length === 0 ? [] : ["An SSH server is not OpenCode's to set up: take those lines out again"];
  }

  /** No list forced over the one the other modules fill together. */
  static forcedIn(patch: string): string[] {
    const forced = /^\+.*\bmkForce\s*(\(\s*)?(\[|$)/m.test(patch);
    return forced ? ["`mkForce` on a list throws away what the other modules put in it: take it out, and leave that package out if nothing else works"] : [];
  }

  static async ofCheckout(directory: string): Promise<string[]> {
    const diff = ["-C", directory, "diff", "--cached", "--no-renames", "-z"];
    const [raw, counts, patch] = await Promise.all([Bun.$`git ${diff} --raw --abbrev=40`.text(), Bun.$`git ${diff} --numstat`.text(), Bun.$`git -C ${directory} diff --cached --unified=0 -- ${"*.nix"}`.text()]);
    return [...PatchGuard.problems(raw, counts), ...PatchGuard.sshIn(patch), ...PatchGuard.forcedIn(patch)];
  }
}

if (import.meta.main) {
  const problems = await PatchGuard.ofCheckout(Bun.argv[2] ?? ".");
  for (const problem of problems) console.log(problem);
  if (problems.length > 0) process.exitCode = 1;
}
