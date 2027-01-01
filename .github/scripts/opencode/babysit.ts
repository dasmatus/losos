// Finds the pull requests OpenCode should work on again, and writes the
// prompt for one of them. For opencode-babysit.yml.
//
//   READ_TOKEN=… REPO=owner/name bun .github/scripts/opencode/babysit.ts pick
//   … PULL=12 bun .github/scripts/opencode/babysit.ts prompt OUT_DIRECTORY
//
// `pick` prints `pulls=<JSON list>` for $GITHUB_OUTPUT. `prompt` writes
// prompt.md, and comment.md: the end of the comment that records the round.

import { PullReader } from "./pull-reader.ts";
import type { PullState } from "./pull-state.ts";

class Babysitter {
  private readonly reader = new PullReader(Bun.env.READ_TOKEN ?? "", Bun.env.REPO ?? "");

  async pick(): Promise<void> {
    const only = Number(Bun.env.PULL || 0);
    const ready = [];
    for (const pull of await this.reader.ours()) {
      if (only !== 0 && pull.number !== only) continue;
      if ((await this.reader.state(pull.number)).ready()) ready.push(pull);
    }
    console.error(ready.length === 0 ? "Nothing to do." : `Working on ${ready.map(({ number }) => `#${number}`).join(", ")}.`);
    console.log(`pulls=${JSON.stringify(ready)}`);
  }

  private async material(state: PullState): Promise<string> {
    const asked = state.asked().map(({ path, line, body }) => `${path ? `${path}${line ? `:${line}` : ""}: ` : ""}${body}`);
    const logs = state.broken().slice(0, 3).map(async (check) => `### Failed check: ${check.name}\n\n${await this.reader.log(check)}`);
    const reviews = asked.length === 0 ? [] : [`### What the reviewers ask for\n\n${asked.join("\n\n").slice(-12_000)}`];
    return [...reviews, ...(await Promise.all(logs))].join("\n\n");
  }

  async prompt(out: string): Promise<void> {
    const state = await this.reader.state(Number(Bun.env.PULL));
    const rules = await Bun.file(`${import.meta.dir}/rules.md`).text();
    const task =
      "This checkout is a pull request that is open already. Do what its reviewers ask and mend what makes its checks fail, no more. `git` history is not part of the task. If a check fails for a reason outside this pull request, leave it and say so.";
    await Bun.write(`${out}/prompt.md`, `${rules}\n${task}\n\n## The material\n\n${await this.material(state)}`);
    const last = state.last() ? "This was the last round; from here it needs a person.\n\n" : "";
    await Bun.write(`${out}/comment.md`, `${last}${state.marker()}`);
  }
}

const sitter = new Babysitter();
if (Bun.argv[2] === "pick") await sitter.pick();
else await sitter.prompt(Bun.argv[3] ?? "");
