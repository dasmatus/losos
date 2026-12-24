// The branch update bot: merges each open pull request's base into its
// branch when the branch is behind, its checks have finished and nothing
// conflicts. Run by .github/workflows/branch-update.yml; the header there
// says when and with which token.
//
//   PUSH_TOKEN=… READ_TOKEN=… REPO=owner/name bun .github/scripts/branch-update.ts
//
// Without a working PUSH_TOKEN, or with DRY_RUN=true, it only reports.

import { GitHubApi } from "./branch-update-github.ts";
import { UpdatePlanner, Verdict, type PullSummary } from "./branch-update-plan.ts";

type Row = { readonly pull: PullSummary; readonly verdict: string };

export class BranchUpdater {
  private readonly rows: Row[] = [];

  constructor(
    private readonly api: GitHubApi,
    private readonly dryRun: boolean,
  ) {}

  /** One pass over every open pull request, bottom of each stack first. */
  async run(): Promise<Row[]> {
    const planner = new UpdatePlanner(await this.api.openPulls());
    for (const pull of planner.bottomUp()) {
      try {
        this.rows.push({ pull, verdict: await this.visit(planner, pull) });
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        console.log(`::warning::#${pull.number}: ${message}`);
        this.rows.push({ pull, verdict: `error: ${message}` });
      }
    }
    return this.rows;
  }

  /** Decide for one pull request and act on the decision. */
  async visit(planner: UpdatePlanner, pull: PullSummary): Promise<string> {
    if (pull.draft) return Verdict.Draft;
    if (pull.held) return Verdict.Held;
    if (pull.fork) return Verdict.Fork;
    const behindBy = await this.api.behindBy(pull.base, pull.head);
    const detail = behindBy === 0 ? null : await this.api.pullDetail(pull.number);
    const checksRunning = detail === null ? false : await this.checksRunning(planner, detail.headSha);
    const verdict = planner.verdictFor({
      draft: pull.draft,
      held: pull.held,
      fork: pull.fork,
      behindBy,
      mergeable: detail?.mergeable ?? null,
      checksRunning,
    });
    if (detail === null) return verdict;
    if (verdict === Verdict.Conflict) return this.reportConflict(planner, pull, detail.headSha);
    if (verdict !== Verdict.Update) return verdict;
    return this.update(planner, pull, behindBy);
  }

  /** Whether any check on the head commit is still running. */
  async checksRunning(planner: UpdatePlanner, sha: string): Promise<boolean> {
    const now = new Date();
    return (await this.api.checkRuns(sha)).some((check) => planner.isCheckRunning(check, now));
  }

  /** Merge the base's tip into the branch, or say what would happen. */
  async update(planner: UpdatePlanner, pull: PullSummary, behindBy: number): Promise<string> {
    const what = `${behindBy} commit(s) of ${pull.base}`;
    if (this.dryRun) return `would merge ${what}`;
    const tip = await this.api.branchTip(pull.base);
    const outcome = await this.api.mergeInto(pull.head, tip, planner.mergeMessage(pull.base));
    if (outcome === "conflict") return this.reportConflict(planner, pull, await this.api.branchTip(pull.head));
    return outcome === "merged" ? `merged ${what}` : outcome;
  }

  /** Comment once per head commit that the branch needs a hand. */
  async reportConflict(planner: UpdatePlanner, pull: PullSummary, headSha: string): Promise<string> {
    if (this.dryRun) return Verdict.Conflict;
    if (await this.api.hasComment(pull.number, planner.conflictMarker(headSha))) {
      return `${Verdict.Conflict} (already commented)`;
    }
    await this.api.comment(pull.number, planner.conflictComment(pull.base, headSha));
    return `${Verdict.Conflict} (commented)`;
  }

  /** The pass as a Markdown table for the job summary. */
  summary(heading: string): string {
    const lines = [`### ${heading}`, "", "| Pull request | Base | Result |", "| --- | --- | --- |"];
    for (const { pull, verdict } of this.rows) {
      lines.push(`| #${pull.number} | \`${pull.base}\` | ${verdict} |`);
    }
    return `${lines.join("\n")}\n`;
  }
}

/** Entry point: pick the token, run the pass, write the summary. */
export class BranchUpdateJob {
  async main(): Promise<void> {
    const repo = Bun.env.REPO ?? "";
    const pushToken = Bun.env.PUSH_TOKEN ?? "";
    const readToken = Bun.env.READ_TOKEN ?? pushToken;
    const pushApi = new GitHubApi(pushToken, repo);
    const tokenRefused = pushToken !== "" && !(await pushApi.tokenWorks());
    const canPush = pushToken !== "" && !tokenRefused;
    const dryRun = Bun.env.DRY_RUN === "true" || !canPush;
    if (pushToken === "") {
      console.log("::warning::BRANCH_UPDATE_TOKEN is not set; reporting only, nothing is merged.");
    }
    if (tokenRefused) {
      console.log("::error::the branch update token was refused (expired or revoked?); reporting only.");
    }
    const updater = new BranchUpdater(canPush ? pushApi : new GitHubApi(readToken, repo), dryRun);
    const rows = await updater.run();
    for (const row of rows) console.log(`#${row.pull.number} (${row.pull.head}): ${row.verdict}`);
    const summaryFile = Bun.env.GITHUB_STEP_SUMMARY;
    if (summaryFile) await Bun.write(summaryFile, updater.summary(dryRun ? "Branch update (report only)" : "Branch update"));
    if (tokenRefused) throw new Error("branch update token refused");
  }
}

if (import.meta.main) await new BranchUpdateJob().main();
