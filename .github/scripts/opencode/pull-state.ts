// What a pull request that OpenCode opened needs next, without I/O.
// babysit.ts reads GitHub, asks this file, and writes the prompt.

import { Trust } from "./issue-kinds.ts";

enum Most {
  Rounds = 5,
}

export type Check = {
  readonly id: number;
  readonly name: string;
  readonly status: string;
  readonly conclusion: string | null;
  readonly app: { readonly slug: string };
};

/** A review, or a comment on a line of the diff. */
export type Remark = {
  readonly body: string | null;
  readonly author_association: string;
  readonly submitted_at?: string;
  readonly created_at?: string;
  readonly path?: string;
  readonly line?: number | null;
};

export type Note = { readonly body: string; readonly user: { readonly login: string }; readonly created_at: string };

export class PullState {
  constructor(
    private readonly sha: string,
    private readonly checks: readonly Check[],
    private readonly redOnMain: ReadonlySet<string>,
    private readonly remarks: readonly Remark[],
    private readonly notes: readonly Note[],
  ) {}

  private rounds(): Note[] {
    return this.notes.filter(({ body, user }) => user.login === "github-actions[bot]" && body.includes("<!-- opencode-babysit: "));
  }

  private static when(remark: Remark): string {
    return remark.submitted_at ?? remark.created_at ?? "";
  }

  /** Reviews by people who may write here, since the last round. */
  asked(): Remark[] {
    const seen = this.rounds().map(({ body }) => body.match(/<!-- opencode-babysit: \S+ (\S+) -->/)?.[1] ?? "").sort().at(-1) ?? "";
    return this.remarks.filter(
      (remark) => Trust.writer(remark.author_association) && (remark.body ?? "").trim() !== "" && PullState.when(remark) > seen,
    );
  }

  /** Checks this change broke: red here, green on main, and mendable here. */
  broken(): Check[] {
    if (this.rounds().some(({ body }) => body.includes(`<!-- opencode-babysit: ${this.sha} `))) return [];
    const red = this.checks.filter(({ conclusion }) => conclusion === "failure" || conclusion === "timed_out");
    // The proof needs a person's signing key; `result` only repeats the others.
    const own = red.filter(({ name, app }) => app.slug === "github-actions" && !/^(hooks: signed proof|result:)/.test(name));
    return own.filter(({ name }) => !this.redOnMain.has(name));
  }

  /** Whether to work on it now: checks settled, something to do, rounds left. */
  ready(): boolean {
    if (this.rounds().length >= Most.Rounds) return false;
    if (this.asked().length > 0) return true;
    const settled = this.checks.length > 0 && this.checks.every(({ status }) => status === "completed");
    return settled && this.broken().length > 0;
  }

  /** The hidden line that records this round: the commit, and the newest review read. */
  marker(): string {
    const newest = this.remarks.map((remark) => PullState.when(remark)).sort().at(-1) || "-";
    return `<!-- opencode-babysit: ${this.sha} ${newest} -->`;
  }

  last(): boolean {
    return this.rounds().length === Most.Rounds - 1;
  }
}
