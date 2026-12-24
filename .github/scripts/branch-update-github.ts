// The few REST calls the branch update bot makes, over fetch. Every call
// goes through `request`, which throws on a status the caller did not
// list as expected, with the path and GitHub's message in the error.

import { HoldLabel, type CheckRun, type PullSummary } from "./branch-update-plan.ts";

export type PullDetail = {
  readonly headSha: string;
  readonly mergeable: boolean | null;
};

export type MergeOutcome = "merged" | "nothing to merge" | "conflict" | "refused";

type Reply = { readonly status: number; readonly body: any };

type RawPull = {
  number: number;
  draft: boolean;
  labels: readonly { name: string }[];
  head: { ref: string; sha: string; repo: { full_name: string } | null };
  base: { ref: string };
  mergeable: boolean | null;
};

export class GitHubApi {
  constructor(
    private readonly token: string,
    private readonly repo: string,
  ) {}

  /** One REST call; a status outside `expected` is an error. */
  async request(method: string, path: string, body?: unknown, expected = [200]): Promise<Reply> {
    const response = await fetch(`https://api.github.com${path}`, {
      method,
      headers: {
        Accept: "application/vnd.github+json",
        Authorization: `Bearer ${this.token}`,
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "losos-branch-update",
      },
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const text = await response.text();
    const parsed = text === "" ? null : JSON.parse(text);
    if (!expected.includes(response.status)) {
      throw new Error(`${method} ${path}: ${response.status} ${parsed?.message ?? text}`);
    }
    return { status: response.status, body: parsed };
  }

  /** Whether the token is accepted at all: an expired one answers 401. */
  async tokenWorks(): Promise<boolean> {
    const reply = await this.request("GET", `/repos/${this.repo}`, undefined, [200, 401, 403]);
    return reply.status === 200;
  }

  /** Every open pull request, a hundred per page. */
  async openPulls(): Promise<PullSummary[]> {
    const pulls: PullSummary[] = [];
    for (let page = 1; ; page += 1) {
      const query = `state=open&per_page=100&page=${page}`;
      const reply = await this.request("GET", `/repos/${this.repo}/pulls?${query}`);
      const batch = reply.body as RawPull[];
      pulls.push(...batch.map((raw) => this.summarise(raw)));
      if (batch.length < 100) return pulls;
    }
  }

  /** The fields the planner reads from one raw pull request. */
  summarise(raw: RawPull): PullSummary {
    return {
      number: raw.number,
      draft: raw.draft,
      held: raw.labels.some((label) => label.name === HoldLabel.Name),
      fork: raw.head.repo?.full_name !== this.repo,
      head: raw.head.ref,
      base: raw.base.ref,
    };
  }

  /** Head and mergeability; GitHub may need a moment to compute the latter. */
  async pullDetail(number: number): Promise<PullDetail> {
    for (let attempt = 0; ; attempt += 1) {
      const raw = (await this.request("GET", `/repos/${this.repo}/pulls/${number}`)).body as RawPull;
      if (raw.mergeable !== null || attempt === 2) {
        return { headSha: raw.head.sha, mergeable: raw.mergeable };
      }
      await Bun.sleep(3000);
    }
  }

  /** How many commits of `base` the branch `head` lacks. */
  async behindBy(base: string, head: string): Promise<number> {
    const range = `${encodeURIComponent(base)}...${encodeURIComponent(head)}`;
    const reply = await this.request("GET", `/repos/${this.repo}/compare/${range}?per_page=1`);
    return reply.body.behind_by as number;
  }

  /** The latest check run of every check on a commit. */
  async checkRuns(sha: string): Promise<CheckRun[]> {
    const path = `/repos/${this.repo}/commits/${sha}/check-runs?filter=latest&per_page=100`;
    return (await this.request("GET", path)).body.check_runs as CheckRun[];
  }

  /** The tip of a branch. */
  async branchTip(branch: string): Promise<string> {
    const reply = await this.request("GET", `/repos/${this.repo}/branches/${encodeURIComponent(branch)}`);
    return reply.body.commit.sha as string;
  }

  /** Merge commit `sha` into `branch` on GitHub's side, with our subject. */
  async mergeInto(branch: string, sha: string, message: string): Promise<MergeOutcome> {
    const body = { base: branch, head: sha, commit_message: message };
    const reply = await this.request("POST", `/repos/${this.repo}/merges`, body, [201, 204, 403, 409]);
    if (reply.status === 201) return "merged";
    if (reply.status === 204) return "nothing to merge";
    if (reply.status === 409) return "conflict";
    console.log(`::warning::merging into ${branch} refused: ${reply.body?.message ?? ""}`);
    return "refused";
  }

  /** Whether any comment on the pull request already holds `marker`. */
  async hasComment(number: number, marker: string): Promise<boolean> {
    for (let page = 1; ; page += 1) {
      const path = `/repos/${this.repo}/issues/${number}/comments?per_page=100&page=${page}`;
      const batch = (await this.request("GET", path)).body as { body: string }[];
      if (batch.some((c) => c.body.includes(marker))) return true;
      if (batch.length < 100) return false;
    }
  }

  /** Leave a comment on a pull request. */
  async comment(number: number, body: string): Promise<void> {
    await this.request("POST", `/repos/${this.repo}/issues/${number}/comments`, { body }, [201]);
  }
}
