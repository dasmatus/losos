// Which issues OpenCode may work on, and what is known about each. The
// repository is public, so the rule is who wrote the issue: text from anyone
// else never reaches a model whose change ends up in a pull request.
//
//   - the two reports the repository's own workflows file: a package behind
//     upstream (package-freshness.yml) and a Nix build that failed on main or
//     a tag (.github/actions/nix-build-failure);
//   - an issue the owner or a collaborator wrote, once it is labelled
//     `opencode`. A stranger's issue stays out even with the label, because
//     its author could rewrite it after the label was set.

export enum IssueLabel {
  Ask = "opencode",
  Hold = "no-opencode",
}

export enum IssueKind {
  Freshness = "freshness",
  Build = "build",
  Asked = "asked",
}

export type RawIssue = {
  readonly number: number;
  readonly title: string;
  readonly body: string | null;
  readonly user: { readonly login: string; readonly type: string };
  readonly author_association: string;
  readonly labels: readonly { readonly name: string }[];
  readonly pull_request?: unknown;
};

export class Trust {
  /** Whether GitHub says this person may write to the repository. */
  static writer(association: string): boolean {
    return ["OWNER", "MEMBER", "COLLABORATOR"].includes(association);
  }
}

export class Issue {
  constructor(private readonly raw: RawIssue) {}

  number(): number {
    return this.raw.number;
  }

  private labelled(label: IssueLabel): boolean {
    return this.raw.labels.some(({ name }) => name === label);
  }

  private fromWorkflow(): boolean {
    return this.raw.user.type === "Bot" && this.raw.user.login === "github-actions[bot]";
  }

  /** What kind of work this is, or null when OpenCode must leave it alone. */
  kind(): IssueKind | null {
    if (this.raw.pull_request !== undefined || this.labelled(IssueLabel.Hold)) return null;
    if (this.fromWorkflow()) {
      if (this.raw.body?.startsWith("<!-- package-freshness -->")) return IssueKind.Freshness;
      return this.target() === "" ? null : IssueKind.Build;
    }
    return Trust.writer(this.raw.author_association) && this.labelled(IssueLabel.Ask) ? IssueKind.Asked : null;
  }

  /** The flake output a build report names, or "" when there is none. */
  target(): string {
    return this.raw.title.match(/^\[nix\] Build failed on [^:\s]+: (\.#[A-Za-z0-9._-]+)$/)?.[1] ?? "";
  }

  /** The packages a freshness report calls behind, as `name version`. */
  private behind(): string[] {
    const rows = (this.raw.body ?? "").split("\n").filter((line) => line.endsWith("| **behind** |"));
    return rows.map((row) => row.split("|").slice(1, 4).filter((_, cell) => cell !== 1).join(" ").trim());
  }

  /** The comment that says this issue, as it stands now, was worked on. */
  marker(): string {
    const state = this.kind() === IssueKind.Freshness ? Bun.hash(this.behind().sort().join("\n")).toString(16) : "once";
    return `<!-- opencode-issue: ${state} -->`;
  }

  /** A build report ends when it is fixed; the package report outlives one fix. */
  reference(): string {
    return `${this.kind() === IssueKind.Freshness ? "Refs" : "Closes"} #${this.raw.number}`;
  }

  title(): string {
    return this.raw.title;
  }

  /** The text for the prompt. The end counts: a build log fails there. */
  text(): string {
    const body = this.raw.body ?? "";
    return `${this.raw.title}\n\n${body.length > 24_000 ? `${body.slice(0, 2_000)}\n[...]\n${body.slice(-22_000)}` : body}`;
  }
}
