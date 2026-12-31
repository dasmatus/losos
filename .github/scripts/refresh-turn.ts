#!/usr/bin/env bun
// Whether today's lockfile refresh may replace the one before it.
//
//   bun .github/scripts/refresh-turn.ts BRANCH    prints why not, or nothing
//
// The refresh force-pushes its branch. While CI still runs on the open pull
// request a new push would start it over, every day, and nothing would ever
// merge. A commit someone added to get it green would be lost.

export type OpenRefresh = { number: number; authors: string[]; ciRuns: string[] };

export class RefreshTurn {
  constructor(private readonly open: OpenRefresh | undefined) {}

  /** Why the open pull request has to stay as it is, or "" when it may be replaced. */
  waitsFor(): string {
    if (!this.open) return "";
    const person = this.open.authors.find((name) => name !== "github-actions[bot]");
    if (person) return `#${this.open.number} has a commit by ${person}`;
    if (this.open.ciRuns.some((status) => status !== "completed")) return `CI is still running on #${this.open.number}`;
    return "";
  }
}

class RefreshPull {
  constructor(private readonly repository: string) {}

  async open(branch: string): Promise<OpenRefresh | undefined> {
    const owner = this.repository.split("/")[0];
    const pulls = await this.get<{ number: number; head: { sha: string } }[]>(`pulls?state=open&head=${owner}:${branch}`);
    const pull = pulls[0];
    if (!pull) return undefined;
    // A merge of main into the branch holds no work of its own.
    const commits = await this.get<{ parents: unknown[]; commit: { author: { name: string } } }[]>(`pulls/${pull.number}/commits?per_page=100`);
    const authors = commits.filter((one) => one.parents.length < 2).map((one) => one.commit.author.name);
    const runs = await this.get<{ workflow_runs: { status: string }[] }>(`actions/workflows/ci.yml/runs?head_sha=${pull.head.sha}`);
    return { number: pull.number, authors, ciRuns: runs.workflow_runs.map((run) => run.status) };
  }

  private async get<T>(path: string): Promise<T> {
    return (await Bun.$`gh api ${`repos/${this.repository}/${path}`}`.json()) as T;
  }
}

if (import.meta.main) {
  const pull = new RefreshPull(Bun.env.GITHUB_REPOSITORY ?? "dasmatus/losos");
  console.log(new RefreshTurn(await pull.open(Bun.argv[2] ?? "")).waitsFor());
}
