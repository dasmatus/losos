#!/usr/bin/env bun
// What OpenCode may change to get a lockfile refresh through the Git hooks
// (lockfile-updates.yml). Nobody reads its commit before it is on main, so it
// may fix the code that uses a library, and never what checks that code.
//
//   bun .github/scripts/refresh-fix.ts BASE REF    fails when a commit of
//   BASE..REF after the first, which is the refresh itself, goes too far

export class RefreshFix {
  /** `diff` is one commit as `git show --no-renames --unified=0` prints it. */
  constructor(private readonly diff: string) {}

  /** Every reason to refuse the change; none when it may go to main. */
  refused(): string[] {
    const paths = this.paths();
    return [
      ...paths.filter((path) => RefreshFix.guarded(path)).map((path) => `${path} is not for OpenCode to change`),
      ...(paths.length > 20 ? [`it changes ${paths.length} files, more than 20`] : []),
      ...(/^deleted file mode/m.test(this.diff) ? ["it deletes a file"] : []),
      ...this.lostTests().map((name) => `the test "${name}" is gone`),
      ...(this.lines("+").some((line) => RefreshFix.silences(line)) ? ["it switches a test or a check off"] : []),
    ];
  }

  /** Workflows, hooks, gates and their lists, locks, keys and the rules for agents. */
  static guarded(path: string): boolean {
    return [
      /^\.github\//,
      /^(.*\/)?(\.claude|\.opencode)\//,
      /(^|\/)(CLAUDE|AGENTS)\.md$/,
      /^nix\/(hooks|keys|rule-debt|code-rules|gray-text|ai-prompts|versions)\//,
      /^nix\/check-[^/]*$/,
      /^nix\/[^/]*\.json$/,
      /^nix\/version\.nix$/,
      /^nix\/tests\/(invariants|hardening)\.nix$/,
      /^(crates\.json|devenv\.nix|clippy\.toml|rustfmt\.toml)$/,
      /(^|\/)[^/]*\.lock$/,
      /(^|\/)operators\.json$/,
    ].some((rule) => rule.test(path));
  }

  private static silences(line: string): boolean {
    return /#!?\[(ignore|allow|expect|cfg_attr)\b|\b(test|it|describe)\.(skip|todo|only)\b|LOSOS_HOOKS_SKIP/.test(line);
  }

  private paths(): string[] {
    return [...this.diff.matchAll(/^diff --git a\/(.+) b\/\1$/gm)].map((match) => match[1] ?? "");
  }

  private lines(sign: "+" | "-"): string[] {
    return this.diff.split("\n").filter((line) => line.startsWith(sign) && !line.startsWith(sign.repeat(3)));
  }

  private lostTests(): string[] {
    const names = (lines: string[]) =>
      lines.flatMap((line) => [line.match(/\bfn ([a-z0-9_]+)\s*\(/)?.[1], line.match(/\b(?:test|it)\((["'`])(.+?)\1/)?.[2]]).filter((name) => name !== undefined);
    const kept = new Set(names(this.lines("+")));
    return names(this.lines("-")).filter((name) => !kept.has(name));
  }
}

if (import.meta.main) {
  const [base, ref] = Bun.argv.slice(2);
  const commits = (await Bun.$`git rev-list --reverse ${`${base}..${ref}`}`.text()).split("\n").filter(Boolean);
  const reasons: string[] = [];
  for (const commit of commits.slice(1)) {
    reasons.push(...new RefreshFix(await Bun.$`git show --no-renames --unified=0 --format= ${commit}`.text()).refused());
  }
  if (reasons.length > 0) throw new Error(`OpenCode's fix is refused:\n  ${reasons.join("\n  ")}`);
}
