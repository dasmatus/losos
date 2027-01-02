// Asks cache.nixos.org what a store path refers to.

enum Cache {
  Address = "https://cache.nixos.org",
}

enum Limit {
  AtOnce = 40,
  Tries = 4,
}

export class PublicCache {
  constructor(private readonly get: (url: string) => Promise<Response> = (url) => fetch(url)) {}

  /** The references of each path the cache has. A path it lacks is left out. */
  async references(paths: readonly string[]): Promise<Map<string, string[]>> {
    const found = new Map<string, string[]>();
    const waiting = [...paths];
    const worker = async () => {
      for (let path = waiting.pop(); path !== undefined; path = waiting.pop()) {
        const references = await this.ask(path);
        if (references) found.set(path, references);
      }
    };
    await Promise.all(Array.from({ length: Limit.AtOnce }, worker));
    return found;
  }

  private async ask(path: string): Promise<string[] | null> {
    const url = `${Cache.Address}/${path.slice(0, 32)}.narinfo`;
    for (let tries = 1; ; tries += 1) {
      const answer = await this.get(url).catch(() => null);
      if (answer?.status === 404) return null;
      if (answer?.ok) return (await answer.text()).match(/^References:(.*)$/m)?.[1].split(" ").filter(Boolean) ?? [];
      if (tries === Limit.Tries) throw new Error(`${url} did not answer`);
      await Bun.sleep(1000 * tries);
    }
  }
}
