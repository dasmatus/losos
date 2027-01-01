// The last step of opencode-issues.yml: says on the issue what came of it
// and, for a fix that is pushed, opens the pull request first.
//
//   bun .github/scripts/opencode/open-pull.ts RESULT_DIRECTORY
//
// Needs REPO, ISSUE, BRANCH, RUN_URL, READ_TOKEN (comments, as the workflow's
// bot) and PUSH_TOKEN (opens the pull request, so that CI starts on it).

import { GitHubApi } from "../branch-update-github.ts";
import { Template } from "../pr-text.ts";
import { Answer } from "./answer.ts";
import { Issue, type RawIssue } from "./issue-kinds.ts";
import { PullBody } from "./pull-body.ts";

class IssueReport {
  private readonly repo = Bun.env.REPO ?? "";
  private readonly bot = new GitHubApi(Bun.env.READ_TOKEN ?? "", this.repo);

  constructor(private readonly results: string) {}

  private async read(name: string): Promise<string> {
    const file = Bun.file(`${this.results}/${name}`);
    return (await file.exists()) ? (await file.text()).trim() : "";
  }

  async issue(): Promise<Issue> {
    return new Issue((await this.bot.request("GET", `/repos/${this.repo}/issues/${Number(Bun.env.ISSUE)}`)).body as RawIssue);
  }

  async pullBody(issue: Issue): Promise<PullBody> {
    const template = new Template(await Bun.file(`${import.meta.dir}/../../pull_request_template.md`).text());
    const built = (await this.read("built")).split("\n").filter((target) => /^\.#[A-Za-z0-9._-]+$/.test(target));
    return new PullBody(issue, await Answer.read(`${this.results}/answer.md`), built, (await this.read("model")).replace(/[^\w.\/-]/g, ""), template);
  }

  private async open(issue: Issue): Promise<number> {
    const text = await this.pullBody(issue);
    const owner = new GitHubApi(Bun.env.PUSH_TOKEN ?? "", this.repo);
    const body = { title: text.title(), body: text.text(), head: Bun.env.BRANCH, base: Bun.env.BASE ?? "main" };
    return (await owner.request("POST", `/repos/${this.repo}/pulls`, body, [201])).body.number as number;
  }

  async run(): Promise<void> {
    const outcome = await this.read("outcome");
    if (outcome === "silent" || outcome === "") return console.log("::warning::No free model answered; the next run asks again.");
    const issue = await this.issue();
    const run = `[run](${Bun.env.RUN_URL})`;
    const words: Record<string, string> = {
      fine: `\`${issue.target()}\` builds on \`main\` now, so there is nothing to fix. Closing (${run}).`,
      none: `OpenCode found no cause it could point at and changed nothing (${run}). This one needs a person.`,
      failed: `OpenCode tried three times and the checks still failed, so nothing was pushed (${run}). This one needs a person.`,
    };
    const said = outcome === "fixed" ? `OpenCode opened #${await this.open(issue)} for this.` : words[outcome];
    if (said === undefined) throw new Error(`open-pull: unknown outcome ${outcome}`);
    await this.bot.comment(issue.number(), `${said}\n\n${issue.marker()}`);
    if (outcome === "fine") await this.bot.request("PATCH", `/repos/${this.repo}/issues/${issue.number()}`, { state: "closed" });
  }
}

const report = new IssueReport(Bun.argv[2] ?? "");
if (Bun.env.TITLE_ONLY) console.log((await report.pullBody(await report.issue())).title());
else await report.run();
