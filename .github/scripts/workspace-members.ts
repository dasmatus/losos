// Which folders of a checkout are crates of its Cargo workspace, read from
// the root Cargo.toml. A crate outside it, such as a test's fixture, has a
// version of its own.

export class WorkspaceMembers {
  private constructor(
    private readonly members: string[],
    private readonly excluded: string[],
  ) {}

  /** `root` is the text of the root Cargo.toml. */
  static read(root: string): WorkspaceMembers {
    return new WorkspaceMembers(WorkspaceMembers.list(root, "members"), WorkspaceMembers.list(root, "exclude"));
  }

  /** Whether `dir` is one of the members; a * in a member's path counts. */
  has(dir: string): boolean {
    return !this.excludes(dir) && this.members.some((path) => new Bun.Glob(path).match(dir));
  }

  /** Whether the root manifest names `dir` as outside the workspace. */
  excludes(dir: string): boolean {
    return this.excluded.includes(dir);
  }

  private static list(root: string, key: "members" | "exclude"): string[] {
    const block = root.match(new RegExp(`^${key}\\s*=\\s*\\[([^\\]]*)\\]`, "m"));
    return [...(block?.[1] ?? "").matchAll(/"([^"]+)"/g)].map((entry) => entry[1] ?? "");
  }
}
