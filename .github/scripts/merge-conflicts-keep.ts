// A check of the merge conflict bot (.github/workflows/merge-conflicts.yml):
// nothing either side added may vanish in the resolution. For each
// conflicted file it reads the common ancestor, the branch's side and the
// base's side from the index (stages 1, 2 and 3, so run it before
// `git add`), and the resolved file from the working tree. Every name
// (a run of letters, digits, `_`, `.`, `/`, `-`, not a bare number, which
// both sides may well change) that one side added to the ancestor must still
// be in the resolved file; a resolution that drops one,
// say a test the branch put in a long `&&` chain, is refused.
//
//   bun .github/scripts/merge-conflicts-keep.ts <path>...
//
// Fails, with one line per lost name, when anything is missing.

export class AddedNames {
  /** The names in one version of a file; an absent version has none. */
  names(text: string): Set<string> {
    const found = text.match(/[A-Za-z0-9_][A-Za-z0-9_./-]*/g) ?? [];
    return new Set(found.filter((name) => !/^[0-9]+$/.test(name)));
  }

  /** What either side added to the ancestor and the resolution lost. */
  lost(ancestor: string, ours: string, theirs: string, resolved: string): string[] {
    const before = this.names(ancestor);
    const after = this.names(resolved);
    const added = new Set([...this.names(ours), ...this.names(theirs)].filter((name) => !before.has(name)));
    return [...added].filter((name) => !after.has(name)).sort();
  }

  /** One stage of a conflicted path from the index, empty when absent. */
  async stage(stage: number, path: string): Promise<string> {
    const shown = Bun.spawnSync(["git", "show", `:${stage}:${path}`], { stderr: "ignore" });
    return shown.exitCode === 0 ? shown.stdout.toString() : "";
  }

  /** Check every path; true when nothing was lost. */
  async check(paths: string[]): Promise<boolean> {
    let clean = true;
    for (const path of paths) {
      const file = Bun.file(path);
      const resolved = (await file.exists()) ? await file.text() : "";
      const missing = this.lost(
        await this.stage(1, path),
        await this.stage(2, path),
        await this.stage(3, path),
        resolved,
      );
      for (const name of missing) console.log(`${path}: lost "${name}", which one side added`);
      clean &&= missing.length === 0;
    }
    return clean;
  }
}

if (import.meta.main) {
  const clean = await new AddedNames().check(Bun.argv.slice(2));
  if (!clean) throw new Error("the resolution lost names that one side added");
}
