// The title and description of a pull request OpenCode wrote, on the
// headings of .github/pull_request_template.md.

import { Template } from "../pr-text.ts";
import type { Answer } from "./answer.ts";
import { IssueKind, type Issue } from "./issue-kinds.ts";

export class PullBody {
  constructor(
    private readonly issue: Issue,
    private readonly answer: Answer,
    private readonly built: readonly string[],
    private readonly model: string,
    private readonly template: Template,
  ) {}

  title(): string {
    const fallback = this.issue.kind() === IssueKind.Freshness ? "fix(nix): carry newer system packages" : `fix: what #${this.issue.number()} reports`;
    return this.answer.title(fallback);
  }

  private tested(): string {
    const ran = `not run as a whole. \`nix/check-code.ts\` and \`nix/check-flake.ts\` passed before the push, CI runs the rest`;
    const builds = this.built.length === 0 ? "nothing beyond that was built" : `built: ${this.built.map((target) => `\`${target}\``).join(", ")}`;
    return this.template
      .testedLines()
      .map((label, line) => `- ${label}: ${line === 0 ? `${ran}; ${builds}.` : "not run before the push. See CI."}`)
      .join("\n");
  }

  text(): string {
    return [
      this.issue.reference(),
      `Before: ${this.answer.said("Before", `what #${this.issue.number()} describes.`)}`,
      `After: ${this.answer.said("After", "the checks named under Tested pass.")}`,
      "## Screenshots",
      "No visible change. None is claimed, and the workflow that wrote this has no browser; if a page looks different, take pictures before merging.",
      "## How",
      this.answer.said("How", "OpenCode gave no explanation; read the diff."),
      "## Tested",
      this.tested(),
      "## Notes for the reviewer",
      `OpenCode (\`${this.model}\`) wrote this change and the text above from #${this.issue.number()}, without a person in between. Another run of OpenCode (\`opencode-babysit.yml\`) works on it when a check fails or a maintainer leaves a review. It never merges itself. The label \`no-opencode\` stops that.`,
    ].join("\n\n");
  }
}
