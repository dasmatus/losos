/** Starts a release tag's workflows again after the history scrub moved the tag.
 *
 * Each line of the moved-refs file is `old new ref`. actions/checkout refuses
 * a run started for the tag's old commit, and the scrub's own push starts no
 * runs, so unfinished runs are cancelled and started again on the tag. */

import { type TagRun, TagRestartPlan } from "./moved-tag-plan.ts";

class MovedTags {
  constructor(
    private readonly repository: string,
    private readonly movedRefsPath: string,
  ) {}

  async restartAll(): Promise<void> {
    const file = Bun.file(this.movedRefsPath);
    if (!(await file.exists()) || file.size === 0) return;
    for (const line of (await file.text()).split("\n")) {
      const [old, , ref] = line.trim().split(/\s+/);
      if (!ref?.startsWith("refs/tags/v")) continue;
      await this.restart(ref.slice("refs/tags/".length), old);
    }
  }

  private async restart(tag: string, old: string): Promise<void> {
    const path = `repos/${this.repository}/actions/runs?event=push&head_sha=${old}&per_page=100`;
    const query = "[.workflow_runs[] | {id, status, tag: .head_branch, workflow: .workflow_id, name}]";
    const runs = (await Bun.$`gh api ${path} --jq ${query}`.json()) as TagRun[];
    for (const run of new TagRestartPlan(runs, tag).unfinished()) {
      console.log(`starting ${run.name} again on ${tag}; run ${run.id} is of ${old}`);
      await this.post(`runs/${run.id}/cancel`, []);
      await this.post(`workflows/${run.workflow}/dispatches`, ["-f", `ref=${tag}`]);
    }
  }

  private async post(path: string, fields: string[]): Promise<void> {
    const sent = await Bun.$`gh api -X POST repos/${this.repository}/actions/${path} ${fields}`.quiet().nothrow();
    if (sent.exitCode !== 0) console.log(`::warning::${path} was refused: ${sent.stderr.toString().trim()}`);
  }
}

if (Bun.env.GITHUB_REPOSITORY === undefined) throw new Error("GITHUB_REPOSITORY is not set");
await new MovedTags(Bun.env.GITHUB_REPOSITORY, Bun.argv[2] ?? "moved-refs").restartAll();
