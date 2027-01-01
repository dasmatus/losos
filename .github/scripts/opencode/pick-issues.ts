// Lists the issues OpenCode works on next, for opencode-issues.yml.
//
//   READ_TOKEN=… REPO=owner/name [ISSUE=12] bun .github/scripts/opencode/pick-issues.ts
//
// Prints `issues=<JSON list>` for $GITHUB_OUTPUT, each entry
// `{ number, target }`. An issue is taken once: a comment by this bot holds
// its marker afterwards (issue-kinds.ts). Naming one with ISSUE takes it again.

import { GitHubApi } from "../branch-update-github.ts";
import { Issue, type RawIssue } from "./issue-kinds.ts";

enum Most {
  AtOnce = 2,
}

type Comment = { readonly body: string; readonly user: { readonly login: string } };

export type PickedIssue = { readonly number: number; readonly target: string };

export class IssuePicker {
  constructor(
    private readonly api: GitHubApi,
    private readonly repo: string,
  ) {}

  private async pages<T>(path: string): Promise<T[]> {
    const all: T[] = [];
    for (let page = 1; ; page += 1) {
      const batch = (await this.api.request("GET", `/repos/${this.repo}/${path}per_page=100&page=${page}`)).body as T[];
      all.push(...batch);
      if (batch.length < 100) return all;
    }
  }

  private async open(only: number | null): Promise<Issue[]> {
    if (only === null) return (await this.pages<RawIssue>("issues?state=open&")).map((raw) => new Issue(raw));
    return [new Issue((await this.api.request("GET", `/repos/${this.repo}/issues/${only}`)).body as RawIssue)];
  }

  private async worked(issue: Issue): Promise<boolean> {
    const comments = await this.pages<Comment>(`issues/${issue.number()}/comments?`);
    return comments.some(({ body, user }) => user.login === "github-actions[bot]" && body.includes(issue.marker()));
  }

  /** The issues to work on, oldest first, without those that have a pull request open. */
  async pick(only: number | null): Promise<PickedIssue[]> {
    const branches = (await this.api.openPulls()).filter((pull) => !pull.fork).map((pull) => pull.head);
    const picked: PickedIssue[] = [];
    for (const issue of (await this.open(only)).sort((left, right) => left.number() - right.number())) {
      if (picked.length === Most.AtOnce) break;
      if (issue.kind() === null) continue;
      if (branches.some((branch) => branch.startsWith(`bot/issue-${issue.number()}-`))) continue;
      if (only === null && (await this.worked(issue))) continue;
      picked.push({ number: issue.number(), target: issue.target() });
    }
    return picked;
  }
}

if (import.meta.main) {
  const repo = Bun.env.REPO ?? "";
  const picker = new IssuePicker(new GitHubApi(Bun.env.READ_TOKEN ?? "", repo), repo);
  const issues = await picker.pick(Bun.env.ISSUE ? Number(Bun.env.ISSUE) : null);
  console.error(issues.length === 0 ? "No issue to work on." : `Working on ${issues.map(({ number }) => `#${number}`).join(", ")}.`);
  console.log(`issues=${JSON.stringify(issues)}`);
}
