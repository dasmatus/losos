#!/usr/bin/env bun
// check-code: every code rule that needs Bun alone, in one run.
//
//   bun nix/check-code.ts           the whole tree
//   bun nix/check-code.ts COMMIT    the same, with check-baselines comparing
//                                   against that commit (CI: HEAD^1)
//
// The gates are independent, so all of them run and all of them report. CI's
// `pins` job, pre-push and `devenv test` run this; the rules for Rust's
// syntax are cargo losos-rules (losos-project/common's).

class CodeGates {
  private static commands(commit: string[]): string[][] {
    return [
      ["nix/check-lines.ts"],
      ["nix/check-rules.ts"],
      ["nix/check-tree.ts"],
      ["nix/check-gray.ts"],
      ["nix/check-prompts.ts"],
      ["nix/check-versions.ts"],
      ["nix/check-baselines.ts", ...commit],
      ["test", "./tools/cache-functions/tests", "./nix/code-rules", "./nix/gray-text", "./nix/ai-prompts", "./nix/cached", "./nix/versions", ...["pr-text", "crate-version", "sync-version", "release-tag", "release-scrubbed", "release-name", "release-notes", "release-publisher", "minor-release-plan", "lockfile-refresh", "refresh-fix"].map((name) => `./.github/scripts/${name}.test.ts`), "./.github/scripts/opencode", "./.github/scripts/known-flaws"],
    ];
  }

  private static async one(command: string[]): Promise<boolean> {
    const ran = Bun.spawn([process.execPath, ...command], {
      cwd: `${import.meta.dir}/..`,
      stdout: "pipe",
      stderr: "pipe",
    });
    const said = await Promise.all([new Response(ran.stdout).text(), new Response(ran.stderr).text()]);
    const passed = (await ran.exited) === 0;
    console.log(`── ${command[0]}: ${passed ? "passed" : "FAILED"}\n${said.join("").trim()}`);
    return passed;
  }

  static async run(commit: string[]): Promise<void> {
    const passed = await Promise.all(CodeGates.commands(commit).map((command) => CodeGates.one(command)));
    if (passed.includes(false)) process.exitCode = 1;
  }
}

await CodeGates.run(Bun.argv.slice(2, 3));
