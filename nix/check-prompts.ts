#!/usr/bin/env bun
// check-prompts: every AI feature is told how to word its answers.
//
//   bun nix/check-prompts.ts
//
// A system message in product code is built with `Writing::with(...)`
// (backend/plugins/ai-guard/src/writing.rs), which adds the rule on wording
// to it, or with `Writing::left_to(...)` where the question itself decides.
// nix/check-code.ts runs this, in the hooks and in CI.
import { AiPrompts } from "./ai-prompts/scan.ts";

class PromptGate {
  private readonly root = `${import.meta.dir}/../`;

  async run(): Promise<void> {
    const listed = await Bun.$`git ls-files -z`.cwd(this.root).quiet().text();
    const prompts = new AiPrompts();
    const missing: string[] = [];
    for (const path of listed.split("\0").filter((one) => AiPrompts.reads(one))) {
      const file = Bun.file(`${this.root}${path}`);
      if (!(await file.exists())) continue;
      missing.push(...prompts.scan(await file.text()).map((line) => `${path}:${line}`));
    }
    if (missing.length > 0) {
      console.error(missing.join("\n"));
      throw new Error("check-prompts: a system prompt without the rule on wording: build it with Writing::with (see nix/check-prompts.ts)");
    }
    console.log("check-prompts: every system prompt carries the rule on wording");
  }
}

await new PromptGate().run();
