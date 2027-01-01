#!/usr/bin/env bun
// Runs the Git hooks over today's lockfile refresh, and has OpenCode fix what
// the newer libraries broke (lockfile-updates.yml).
//
//   bun .github/scripts/refresh-checks.ts BASE
//
// HEAD is the refresh, committed on BASE. OpenCode gets two tries. Its changes
// are a commit of their own after the refresh, held to refresh-fix.ts. Fails
// when the hooks still do, and then nothing is pushed.

import { RefreshFix } from "./refresh-fix.ts";
import { type HookRun, RefreshHooks } from "./refresh-hooks.ts";

class RefreshChecks {
  private readonly hooks: RefreshHooks;

  constructor(
    base: string,
    private readonly refresh: string,
    private readonly model: string,
  ) {
    this.hooks = new RefreshHooks(base);
  }

  async run(tries: number): Promise<void> {
    for (let left = tries; ; left -= 1) {
      const run = await this.hooks.run();
      if (run.passed) return;
      const names = run.failed.map((one) => one.name).join(" ");
      if (left === 0) throw new Error(`the Git hooks still fail, nothing is pushed: ${names}`);
      console.log(`::notice::The Git hooks failed (${names}); asking OpenCode, ${left} tries left.`);
      await this.fix(run);
    }
  }

  private async fix(run: HookRun): Promise<void> {
    const rules = await Bun.file(`${import.meta.dir}/refresh-prompt.md`).text();
    const logs = run.failed.slice(0, 8).map((one) => `\n## ${one.name}\n\n${one.log}`).join("\n");
    const changed = await Bun.$`git show --stat --format= ${this.refresh}`.text();
    const prompt = `${rules}\n# The refresh\n\n${changed}\n# The checks that failed\n${logs}`;
    await Bun.$`timeout 40m opencode run --pure --auto --model ${this.model} ${prompt}`;
    await Bun.$`nix develop .#ci -c cargo fmt --all`;
    await this.commit();
  }

  /** One commit for every try: what OpenCode left, squashed onto the refresh. */
  private async commit(): Promise<void> {
    await Bun.$`git add --all && git reset --quiet --soft ${this.refresh}`;
    const diff = await Bun.$`git diff --cached --no-renames --unified=0`.text();
    if (diff === "") throw new Error("OpenCode changed nothing, nothing is pushed");
    const refused = new RefreshFix(diff).refused();
    if (refused.length > 0) throw new Error(`OpenCode's fix is refused:\n  ${refused.join("\n  ")}`);
    await Bun.$`git commit --quiet --message ${"fix(deps): follow the newer libraries"} --message ${`Written by OpenCode (${this.model}) and checked by the Git hooks.`}`;
  }
}

const refresh = (await Bun.$`git rev-parse HEAD`.text()).trim();
await new RefreshChecks(Bun.argv[2] ?? "origin/main", refresh, Bun.env.MODEL ?? "opencode/big-pickle").run(2);
