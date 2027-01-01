// Reads from GitHub what pull-state.ts decides on, and the logs of the
// checks that failed.

import { GitHubApi } from "../branch-update-github.ts";
import { PullState, type Check, type Note, type Remark } from "./pull-state.ts";

export type OpenPull = { readonly number: number; readonly head: string };

export class PullReader {
  private readonly api: GitHubApi;

  constructor(
    private readonly token: string,
    private readonly repo: string,
  ) {
    this.api = new GitHubApi(token, repo);
  }

  private async get<T>(path: string): Promise<T> {
    return (await this.api.request("GET", `/repos/${this.repo}/${path}`)).body as T;
  }

  /** The open pull requests opencode-issues.yml made, without the held ones. */
  async ours(): Promise<OpenPull[]> {
    type Raw = { number: number; labels: { name: string }[]; head: { ref: string; repo: { full_name: string } | null } };
    const pulls = await this.get<Raw[]>("pulls?state=open&per_page=100");
    return pulls
      .filter(({ head }) => head.repo?.full_name === this.repo && /^bot\/issue-\d+-\d+$/.test(head.ref))
      .filter(({ labels }) => !labels.some(({ name }) => name === "no-opencode"))
      .map(({ number, head }) => ({ number, head: head.ref }));
  }

  private async checks(sha: string): Promise<Check[]> {
    return (await this.get<{ check_runs: Check[] }>(`commits/${sha}/check-runs?filter=latest&per_page=100`)).check_runs;
  }

  /** The names of the checks that failed in main's newest finished run. */
  private async redOnMain(): Promise<Set<string>> {
    type Runs = { workflow_runs: { head_sha: string; conclusion: string }[] };
    const runs = await this.get<Runs>("actions/workflows/ci.yml/runs?branch=main&event=push&status=completed&per_page=30");
    const newest = runs.workflow_runs.find(({ conclusion }) => conclusion === "success" || conclusion === "failure");
    if (newest === undefined) return new Set();
    return new Set((await this.checks(newest.head_sha)).filter(({ conclusion }) => conclusion === "failure").map(({ name }) => name));
  }

  async state(number: number): Promise<PullState> {
    const { headSha } = await this.api.pullDetail(number);
    const [checks, main, reviews, lines, notes] = await Promise.all([
      this.checks(headSha),
      this.redOnMain(),
      this.get<Remark[]>(`pulls/${number}/reviews?per_page=100`),
      this.get<Remark[]>(`pulls/${number}/comments?per_page=100`),
      this.get<Note[]>(`issues/${number}/comments?per_page=100`),
    ]);
    return new PullState(headSha, checks, main, [...reviews, ...lines], notes);
  }

  /** The end of a failed job's log, without the time in front of each line. */
  async log(check: Check): Promise<string> {
    const answer = await fetch(`https://api.github.com/repos/${this.repo}/actions/jobs/${check.id}/logs`, {
      headers: { Authorization: `Bearer ${this.token}`, "User-Agent": "losos-opencode" },
    });
    if (!answer.ok) return `(no log: GitHub answered ${answer.status})`;
    const lines = (await answer.text()).replace(/^\S+Z /gm, "").split("\n");
    const failed = lines.findLastIndex((line) => line.startsWith("##[error]"));
    return lines.slice(0, failed + 1 || lines.length).join("\n").slice(-9_000);
  }
}
