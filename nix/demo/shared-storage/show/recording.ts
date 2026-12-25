// One run on disk: the lines the walk wrote (proof.jsonl), the pictures the
// laptop got back, and the single HTML file that plays them again.
export type Told = { kind: string; t: number; src?: string } & Record<string, unknown>;

export class Recording {
  readonly #dir: string;
  get dir() { return this.#dir; }
  constructor(dir: string) {
    this.#dir = dir;
  }

  static async make(home: string): Promise<Recording> {
    const stamp = new Date().toISOString().slice(0, 19).replaceAll(":", "-");
    const dir = `${home}/${stamp}`;
    await Bun.$`mkdir -p ${dir}`.quiet();
    return new Recording(dir);
  }

  /** The newest run that reached its end. */
  static async last(home: string): Promise<string | undefined> {
    const found = await Array.fromAsync(new Bun.Glob("*/losos-demo.html").scan(home)).catch(() => []);
    const newest = found.sort().at(-1);
    return newest && `${home}/${newest}`;
  }

  get report(): string {
    return `${this.#dir}/losos-demo.html`;
  }

  async told(): Promise<Told[]> {
    const file = Bun.file(`${this.#dir}/proof.jsonl`);
    if (!(await file.exists())) return [];
    const text = await file.text();
    // The last line may still be on its way.
    return text.slice(0, text.lastIndexOf("\n") + 1).split("\n").filter(Boolean).map((line) => JSON.parse(line));
  }

  /** A picture by the name the walk gave it, and nothing else in the folder. */
  picture(name: string): Bun.BunFile | undefined {
    return /^[a-z0-9-]+\.png$/.test(name) ? Bun.file(`${this.#dir}/${name}`) : undefined;
  }

  /** The page with the whole run inside, for a machine with none of this. */
  async bind(page: string): Promise<void> {
    const told = await this.told();
    for (const line of told) {
      const picture = line.src && this.picture(line.src);
      if (picture) line.src = `data:image/png;base64,${(await picture.bytes()).toBase64()}`;
    }
    const inside = JSON.stringify(told).replaceAll("<", "\\u003c");
    await Bun.write(this.report, page.replace('id="told">[]', () => `id="told">${inside}`));
  }
}
