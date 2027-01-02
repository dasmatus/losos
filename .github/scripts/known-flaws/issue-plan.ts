// What to change so that the open issues say what today's check found.

import { FlawReport } from "./flaw-report.ts";
import type { GitHub, OpenIssue } from "./github.ts";

export class IssuePlan {
  private readonly standing = new Map<string, OpenIssue>();

  constructor(issues: readonly OpenIssue[]) {
    for (const issue of issues) {
      const name = FlawReport.package(issue.body);
      if (name !== null) this.standing.set(name, issue);
    }
  }

  /** Flaws an open issue names, which may be too old for the daily list. */
  flaws(): string[] {
    return [...new Set([...this.standing.values()].flatMap(({ body }) => FlawReport.flaws(body)))];
  }

  async apply(reports: ReadonlyMap<string, FlawReport>, github: GitHub): Promise<void> {
    for (const [name, report] of reports) {
      const [issue, title, body] = [this.standing.get(name), report.title(), report.body()];
      if (!issue) await github.open(title, body);
      else if (issue.title !== title || issue.body.trim() !== body.trim()) await github.edit(issue.number, { title, body });
    }
    for (const [name, { number }] of this.standing) {
      if (reports.has(name)) continue;
      await github.comment(number, `No serious known flaw is left in the \`${name}\` that LosOS runs, or each one is listed in \`nix/accepted-flaws.json\`.`);
      await github.edit(number, { state: "closed" });
    }
  }
}
