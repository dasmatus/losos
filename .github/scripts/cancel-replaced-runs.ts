/** Cancels the ci runs still building a branch tip the history scrub replaced.
 *
 * Each line of the moved-refs file is `old new ref`. A run of a moved
 * branch's old tip only holds up the new tip's run in ci.yml's concurrency
 * group, so it goes. Pull request runs cancel themselves on the new push. */

enum PendingStatus {
  Queued = "queued",
  InProgress = "in_progress",
  Waiting = "waiting",
  Pending = "pending",
  Requested = "requested",
}

class ReplacedRuns {
  constructor(
    private readonly repository: string,
    private readonly movedRefsPath: string,
  ) {}

  async cancelAll(): Promise<void> {
    const file = Bun.file(this.movedRefsPath);
    if (!(await file.exists()) || file.size === 0) return;
    for (const line of (await file.text()).split("\n")) {
      const [old, replacement, ref] = line.trim().split(/\s+/);
      if (!ref?.startsWith("refs/heads/")) continue;
      await this.cancelBranch(ref.slice("refs/heads/".length), old, replacement);
    }
  }

  private async cancelBranch(branch: string, old: string, replacement: string): Promise<void> {
    const ids = new Set<string>();
    for (const status of Object.values(PendingStatus)) {
      const path = `repos/${this.repository}/actions/workflows/ci.yml/runs?event=push&head_sha=${old}&status=${status}&per_page=100`;
      const query = `.workflow_runs[] | select(.head_branch == "${branch}") | .id`;
      const found = await Bun.$`gh api ${path} --jq ${query}`.text();
      for (const id of found.split("\n").filter(Boolean)) ids.add(id);
    }
    for (const id of ids) {
      console.log(`cancelling ci run ${id} of ${branch} at ${old} (now ${replacement})`);
      const cancel = await Bun.$`gh api -X POST repos/${this.repository}/actions/runs/${id}/cancel`.quiet().nothrow();
      if (cancel.exitCode !== 0) console.log(`::warning::could not cancel ci run ${id}`);
    }
  }
}

if (Bun.env.GITHUB_REPOSITORY === undefined) throw new Error("GITHUB_REPOSITORY is not set");
await new ReplacedRuns(Bun.env.GITHUB_REPOSITORY, Bun.argv[2] ?? "moved-refs").cancelAll();
