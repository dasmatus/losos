/* The catalogue's checks, now that no type checker runs: every entry carries
 * English, Slovak and German, and every literal key the sources hand to t()
 * is in the catalogue, so a gap fails here rather than showing a blank. The
 * terminal client and the pages without JavaScript read the same catalogue. */
import { Glob } from "bun";
import assert from "./assert.ts";
import { MESSAGES } from "../src/i18n/index.ts";

enum Language {
  English = "en",
  Slovak = "sk",
  German = "de",
}

class CatalogueCheck {
  readonly #gaps: string[] = [];
  get gaps() { return this.#gaps; }
  #keysSeen = 0;
  get keysSeen() { return this.#keysSeen; }

  textIsWhole(text: unknown): boolean {
    // An empty string is a real answer: English search words can be none.
    if (typeof text === "string") return true;
    return typeof text === "object" && text !== null && typeof (text as { other?: unknown }).other === "string";
  }

  checkEntries(): void {
    for (const [key, entry] of Object.entries(MESSAGES)) {
      for (const language of Object.values(Language)) {
        const text = (entry as Record<string, unknown>)[language];
        if (!this.textIsWhole(text)) this.#gaps.push(`${key}: no ${language} text`);
      }
    }
  }

  withoutComments(source: string): string {
    // A doc comment's usage example is not a call.
    return source.replace(/\/\*[\s\S]*?\*\//g, "").replace(/^\s*\/\/.*$/gm, "");
  }

  /** The admin UI's Nix build has only this folder, so the Rust sources are
   *  read where the whole repository is. */
  async sources(): Promise<string[]> {
    const files = await Array.fromAsync(new Glob("src/**/*.{ts,tsx}").scan("."));
    if (!(await Bun.file("../../Cargo.toml").exists())) return files;
    for (const crate of ["../tui/src", "../../backend/plugins"]) {
      for await (const file of new Glob("**/*.rs").scan(crate)) if (!file.includes("test")) files.push(`${crate}/${file}`);
    }
    return files;
  }

  async checkUsedKeys(): Promise<void> {
    const known = new Set(Object.keys(MESSAGES));
    for (const file of await this.sources()) {
      const source = this.withoutComments(await Bun.file(file).text());
      for (const match of source.matchAll(/\bt\(\s*"([a-z][A-Za-z0-9_.-]*\.[A-Za-z0-9_.-]+)"/g)) {
        const key = match[1] ?? "";
        this.#keysSeen += 1;
        // The client keeps its own words beside its sources.
        if (!known.has(key) && !key.startsWith("tui.")) this.#gaps.push(`${file}: t("${key}") is not in the catalogue`);
      }
    }
  }
}

const check = new CatalogueCheck();
check.checkEntries();
await check.checkUsedKeys();
assert.deepEqual(check.gaps, []);
assert.ok(check.keysSeen > 1000, `only ${check.keysSeen} t("…") keys found in src/`);
console.log("ok");
