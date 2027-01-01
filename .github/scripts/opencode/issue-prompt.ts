// Writes the prompt for one issue to a file, for opencode-issues.yml.
//
//   READ_TOKEN=… REPO=owner/name ISSUE=12 bun .github/scripts/opencode/issue-prompt.ts OUT
//
// Only the issue's own text goes in. Comments stay out: anyone can write one.

import { GitHubApi } from "../branch-update-github.ts";
import { Issue, IssueKind, type RawIssue } from "./issue-kinds.ts";

class IssuePrompt {
  static async write(out: string): Promise<void> {
    const repo = Bun.env.REPO ?? "";
    const api = new GitHubApi(Bun.env.READ_TOKEN ?? "", repo);
    const issue = new Issue((await api.request("GET", `/repos/${repo}/issues/${Number(Bun.env.ISSUE)}`)).body as RawIssue);
    const kind = issue.kind();
    if (kind === null) throw new Error("issue-prompt: this issue is not one OpenCode may work on");
    const parts = [await Bun.file(`${import.meta.dir}/rules.md`).text()];
    if (kind === IssueKind.Freshness) parts.push(await Bun.file(`${import.meta.dir}/freshness.md`).text());
    parts.push(`Fix what this issue reports.\n\n## The material\n\n${issue.text()}`);
    await Bun.write(out, parts.join("\n"));
  }
}

await IssuePrompt.write(Bun.argv[2] ?? "");
