// Picks the pull requests the merge conflict bot works on: open, not a
// draft, from a branch of this repository, without the `no-conflict-bot`
// label, and refused by GitHub as unmergeable with their base. Run by
// .github/workflows/merge-conflicts.yml, which resolves each one in a job
// of its own; the header there says how.
//
//   READ_TOKEN=… REPO=owner/name [PULL=123] bun .github/scripts/merge-conflicts.ts
//
// Prints `pulls=<JSON list>` for $GITHUB_OUTPUT, each entry
// `{ number, head, base }`.

import { GitHubApi } from "./branch-update-github.ts";

export type ConflictPull = { readonly number: number; readonly head: string; readonly base: string };

type RawPull = {
  number: number;
  draft: boolean;
  head: { ref: string; repo: { full_name: string } | null };
  base: { ref: string };
  labels: { name: string }[];
};

export enum Skip {
  Label = "no-conflict-bot",
}

export class ConflictPicker {
  constructor(
    private readonly api: GitHubApi,
    private readonly repo: string,
  ) {}

  /** Whether the bot may touch this pull request at all. */
  eligible(raw: RawPull): boolean {
    if (raw.draft) return false;
    if (raw.head.repo?.full_name !== this.repo) return false;
    if (!/^[A-Za-z0-9._/-]+$/.test(raw.head.ref) || raw.head.ref.includes("..")) return false;
    return !raw.labels.some((label) => label.name === Skip.Label);
  }

  /** Every open pull request, or only `only` when one is named. */
  async candidates(only: number | null): Promise<RawPull[]> {
    if (only !== null) {
      return [(await this.api.request("GET", `/repos/${this.repo}/pulls/${only}`)).body as RawPull];
    }
    const pulls: RawPull[] = [];
    for (let page = 1; ; page += 1) {
      const query = `state=open&per_page=100&page=${page}`;
      const batch = (await this.api.request("GET", `/repos/${this.repo}/pulls?${query}`)).body as RawPull[];
      pulls.push(...batch);
      if (batch.length < 100) return pulls;
    }
  }

  /** The eligible pull requests that GitHub reports as conflicting. */
  async pick(only: number | null): Promise<ConflictPull[]> {
    const picked: ConflictPull[] = [];
    for (const raw of await this.candidates(only)) {
      if (!this.eligible(raw)) continue;
      const detail = await this.api.pullDetail(raw.number);
      if (detail.mergeable !== false) continue;
      picked.push({ number: raw.number, head: raw.head.ref, base: raw.base.ref });
    }
    return picked;
  }
}

/** Entry point: read the environment, print the list. */
export class ConflictPickJob {
  async main(): Promise<void> {
    const repo = Bun.env.REPO ?? "";
    const only = Bun.env.PULL ? Number(Bun.env.PULL) : null;
    const picker = new ConflictPicker(new GitHubApi(Bun.env.READ_TOKEN ?? "", repo), repo);
    const pulls = await picker.pick(only);
    for (const pull of pulls) console.error(`#${pull.number} (${pull.head}) conflicts with ${pull.base}`);
    console.log(`pulls=${JSON.stringify(pulls)}`);
  }
}

if (import.meta.main) await new ConflictPickJob().main();
