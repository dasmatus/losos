// The branch update bot's decisions, without I/O: which open pull requests
// get their base merged in, in which order, and why the rest are left
// alone. branch-update.ts reads GitHub, asks this file, and acts.

/** Why a pull request is or is not updated in this pass. */
export enum Verdict {
  Update = "update",
  Draft = "draft",
  Held = "labelled no-branch-update",
  Fork = "branch on a fork",
  UpToDate = "up to date",
  Conflict = "conflicts with its base",
  Unknown = "mergeability not computed yet",
  ChecksRunning = "checks still running",
}

/** How long a check may run before the bot stops waiting for it. */
export enum CheckAge {
  // GitHub stops a job after six hours; a check older than this is stuck.
  StaleAfterMinutes = 7 * 60,
}

/** The label that keeps the bot off a branch, such as a stack kept linear. */
export enum HoldLabel {
  Name = "no-branch-update",
}

export type PullSummary = {
  readonly number: number;
  readonly draft: boolean;
  readonly held: boolean;
  readonly fork: boolean;
  readonly head: string;
  readonly base: string;
};

export type PullFacts = {
  readonly draft: boolean;
  readonly held: boolean;
  readonly fork: boolean;
  readonly behindBy: number;
  readonly mergeable: boolean | null;
  readonly checksRunning: boolean;
};

export type CheckRun = {
  readonly status: string;
  readonly started_at: string | null;
};

export class UpdatePlanner {
  private readonly byHead: Map<string, PullSummary>;

  constructor(private readonly pulls: readonly PullSummary[]) {
    this.byHead = new Map(pulls.filter((p) => !p.fork).map((p) => [p.head, p]));
  }

  /** Pull requests on the default branch first, then each stack upwards. */
  bottomUp(): PullSummary[] {
    return [...this.pulls].sort(
      (a, b) => this.stackDepth(a) - this.stackDepth(b) || a.number - b.number,
    );
  }

  /** How many open pull requests sit below this one in its stack. */
  stackDepth(pull: PullSummary): number {
    const seen = new Set<number>([pull.number]);
    let depth = 0;
    let below = this.byHead.get(pull.base);
    while (below !== undefined && !seen.has(below.number)) {
      seen.add(below.number);
      depth += 1;
      below = this.byHead.get(below.base);
    }
    return depth;
  }

  /** First reason that holds wins; only a clean, idle, behind branch updates. */
  verdictFor(facts: PullFacts): Verdict {
    if (facts.draft) return Verdict.Draft;
    if (facts.held) return Verdict.Held;
    if (facts.fork) return Verdict.Fork;
    if (facts.behindBy === 0) return Verdict.UpToDate;
    if (facts.mergeable === false) return Verdict.Conflict;
    if (facts.mergeable === null) return Verdict.Unknown;
    if (facts.checksRunning) return Verdict.ChecksRunning;
    return Verdict.Update;
  }

  /** A check counts as running until it completes or is clearly stuck. */
  isCheckRunning(check: CheckRun, now: Date): boolean {
    if (check.status === "completed") return false;
    if (check.started_at === null) return true;
    const minutes = (now.getTime() - Date.parse(check.started_at)) / 60_000;
    return minutes < CheckAge.StaleAfterMinutes;
  }

  /** The merge commit's subject: git's own, which the history scrub keeps. */
  mergeMessage(base: string): string {
    return `Merge branch '${base}'`;
  }

  /** Hidden marker that keeps the bot to one conflict comment per head. */
  conflictMarker(headSha: string): string {
    return `<!-- branch-update: conflict ${headSha} -->`;
  }

  /** The comment left on a pull request that cannot be updated cleanly. */
  conflictComment(base: string, headSha: string): string {
    return [
      `This branch conflicts with \`${base}\`, so the branch update bot cannot merge \`${base}\` into it.`,
      `Merge \`${base}\` into the branch and resolve the conflicts; the bot keeps it up to date after that.`,
      "",
      this.conflictMarker(headSha),
    ].join("\n");
  }
}
