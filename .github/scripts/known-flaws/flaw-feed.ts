// Reads the NVD: everything published in the last 119 days, and single flaws
// an open issue still names after that. A fix older than that is in nixpkgs.

import { Flaw, type FlawRecord } from "./flaw.ts";

enum Feed {
  Address = "https://services.nvd.nist.gov/rest/json/cves/2.0",
}

enum Limit {
  /** The NVD refuses a window over 120 days. */
  Days = 119,
  Page = 2000,
  /** Without a key it takes five questions in 30 seconds. */
  PauseMs = 6500,
  Tries = 6,
}

type Page = { readonly totalResults: number; readonly vulnerabilities: readonly { readonly cve: FlawRecord }[] };

export class FlawFeed {
  constructor(
    private readonly get: (url: string) => Promise<Response> = (url) => fetch(url),
    private readonly pause: number = Limit.PauseMs,
  ) {}

  async recent(now: Date): Promise<Flaw[]> {
    const start = new Date(now.getTime() - Limit.Days * 86_400_000);
    const range = `noRejected&pubStartDate=${start.toISOString()}&pubEndDate=${now.toISOString()}&resultsPerPage=${Limit.Page}`;
    const flaws: Flaw[] = [];
    for (let from = 0, total = 1; from < total; from += Limit.Page) {
      const page = await this.ask(`${range}&startIndex=${from}`);
      total = page.totalResults;
      flaws.push(...page.vulnerabilities.map(({ cve }) => new Flaw(cve)));
    }
    return flaws;
  }

  async named(ids: readonly string[]): Promise<Flaw[]> {
    const flaws: Flaw[] = [];
    for (const id of ids) flaws.push(...(await this.ask(`cveId=${id}`)).vulnerabilities.map(({ cve }) => new Flaw(cve)));
    return flaws;
  }

  private async ask(question: string): Promise<Page> {
    for (let tries = 1; ; tries += 1) {
      await Bun.sleep(this.pause);
      const answer = await this.get(`${Feed.Address}?${question}`).catch(() => null);
      const page = answer?.ok ? ((await answer.json().catch(() => null)) as Page | null) : null;
      if (page) return page;
      if (tries === Limit.Tries) throw new Error(`the NVD did not answer (${answer?.status ?? "no connection"})`);
      await Bun.sleep(this.pause * tries);
    }
  }
}
