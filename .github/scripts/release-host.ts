/** The releases of one repository on GitHub, through `gh api`. */

export interface ReleaseAsset {
  id: number;
  name: string;
  state: string;
  digest: string | null;
}

export interface Release {
  id: number;
  tag_name: string;
  draft: boolean;
  immutable?: boolean;
  published_at?: string | null;
  assets: ReleaseAsset[];
}

export interface ReleaseHost {
  releases(): Promise<Release[]>;
  release(id: number): Promise<Release>;
  hasTag(tag: string): Promise<boolean>;
  text(asset: ReleaseAsset): Promise<string>;
  setDraft(id: number, draft: boolean): Promise<void>;
  startWorkflow(file: string, inputs: Record<string, string>): Promise<void>;
}

export class GitHubReleases implements ReleaseHost {
  constructor(private readonly repository: string) {}

  static fromEnvironment(): GitHubReleases {
    const repository = Bun.env.GITHUB_REPOSITORY;
    if (!repository) throw new Error("GITHUB_REPOSITORY is not set");
    return new GitHubReleases(repository);
  }

  async releases(): Promise<Release[]> {
    return (await Bun.$`gh api ${this.path("releases?per_page=100")}`.json()) as Release[];
  }

  async release(id: number): Promise<Release> {
    return (await Bun.$`gh api ${this.path(`releases/${id}`)}`.json()) as Release;
  }

  async hasTag(tag: string): Promise<boolean> {
    const found = (await Bun.$`gh api ${this.path(`git/matching-refs/tags/${tag}`)}`.json()) as { ref: string }[];
    return found.some((entry) => entry.ref === `refs/tags/${tag}`);
  }

  async text(asset: ReleaseAsset): Promise<string> {
    return Bun.$`gh api -H ${"Accept: application/octet-stream"} ${this.path(`releases/assets/${asset.id}`)}`.text();
  }

  /** `legacy` keeps a fix for an old version from becoming the latest release. */
  async setDraft(id: number, draft: boolean): Promise<void> {
    const latest = draft ? [] : ["-f", "make_latest=legacy"];
    await Bun.$`gh api -X PATCH ${this.path(`releases/${id}`)} -F draft=${draft} ${latest}`.quiet();
  }

  async startWorkflow(file: string, inputs: Record<string, string>): Promise<void> {
    const fields = Object.entries(inputs).flatMap(([name, value]) => ["-f", `inputs[${name}]=${value}`]);
    await Bun.$`gh api -X POST ${this.path(`actions/workflows/${file}/dispatches`)} -f ref=main ${fields}`.quiet();
  }

  private path(rest: string): string {
    return `repos/${this.repository}/${rest}`;
  }
}
