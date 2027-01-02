// The few things this check asks GitHub.

enum Api {
  Address = "https://api.github.com",
}

enum Limit {
  /** GitHub answers 30 searches a minute. */
  SearchPauseMs = 2200,
  Tries = 4,
}

export type NixpkgsPull = { readonly number: number; readonly title: string; readonly state: string };
export type OpenIssue = { readonly number: number; readonly title: string; readonly body: string };

type SearchItem = { readonly number: number; readonly title: string; readonly state: string; readonly pull_request?: { readonly merged_at: string | null } };
type IssueItem = { readonly number: number; readonly title: string; readonly body: string | null; readonly user: { readonly login: string }; readonly pull_request?: unknown };

export class GitHub {
  constructor(
    private readonly repository: string,
    private readonly token: string,
    private readonly get: (url: string, options: RequestInit) => Promise<Response> = (url, options) => fetch(url, options),
    private readonly pause: number = Limit.SearchPauseMs,
  ) {}

  /**
   * nixpkgs' pull requests that match, newest first, without backports to its
   * stable releases. A token with no right to read pull requests gets issues
   * instead, so finding only those is an error and not "no fix yet".
   */
  async nixpkgs(words: string): Promise<NixpkgsPull[]> {
    await Bun.sleep(this.pause);
    const query = encodeURIComponent(`repo:NixOS/nixpkgs is:pr ${words}`);
    const { items } = await this.ask<{ items: SearchItem[] }>("GET", `/search/issues?q=${query}&sort=created&order=desc&per_page=30`);
    const pulls = items.filter(({ pull_request }) => pull_request);
    if (items.length > 0 && pulls.length === 0) throw new Error(`asked for pull requests, got issues: ${words}`);
    return pulls
      .filter(({ title }) => !/^\[backport/i.test(title))
      .map(({ number, title, state, pull_request }) => ({ number, title, state: pull_request?.merged_at ? "merged" : state }));
  }

  /** Issues this workflow opened. Anyone can copy the marker, so the author counts. */
  async issues(): Promise<OpenIssue[]> {
    const found: OpenIssue[] = [];
    for (let page = 1; ; page += 1) {
      const items = await this.ask<IssueItem[]>("GET", `/repos/${this.repository}/issues?state=open&creator=github-actions%5Bbot%5D&per_page=100&page=${page}`);
      found.push(...items.filter((item) => !item.pull_request && item.user.login === "github-actions[bot]").map(({ number, title, body }) => ({ number, title, body: body ?? "" })));
      if (items.length < 100) return found;
    }
  }

  async open(title: string, body: string): Promise<void> {
    await this.ask("POST", `/repos/${this.repository}/issues`, { title, body });
  }

  async edit(number: number, change: { title?: string; body?: string; state?: string }): Promise<void> {
    await this.ask("PATCH", `/repos/${this.repository}/issues/${number}`, change);
  }

  async comment(number: number, body: string): Promise<void> {
    await this.ask("POST", `/repos/${this.repository}/issues/${number}/comments`, { body });
  }

  private async ask<Answer>(method: string, path: string, body?: unknown): Promise<Answer> {
    const headers = { Accept: "application/vnd.github+json", ...(this.token && { Authorization: `Bearer ${this.token}` }) };
    for (let tries = 1; ; tries += 1) {
      const answer = await this.get(`${Api.Address}${path}`, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
      if (answer.ok) return (await answer.json()) as Answer;
      const limited = answer.status === 403 || answer.status === 429;
      if (!limited || tries === Limit.Tries) throw new Error(`${method} ${path}: ${answer.status} ${(await answer.text()).slice(0, 200)}`);
      await Bun.sleep(Number(answer.headers.get("retry-after") ?? 30) * 1000);
    }
  }
}
