/* The binary cache's stats page into dist-cache-stats/, the folder
 * tools/ghcr-cache serves at /stats (LOSOS_GHCR_CACHE_PAGE). Each file has a
 * packed copy beside it, so the proxy never compresses anything itself.
 *
 *   bun scripts/build-cache-stats.ts [--outdir DIR]
 */
import type { BunPlugin } from "bun";
import tailwind from "bun-plugin-tailwind";
import { production } from "../build";

enum Place {
  Out = "dist-cache-stats",
  Public = "/stats/",
}

class CacheStatsBuild {
  readonly #root = import.meta.dirname.replace(/[\\/]scripts$/, "");
  readonly #fonts = Bun.env["LOSOS_FONTS"];
  readonly #out: string;

  constructor(out: string) {
    this.#out = out;
  }

  /** This page's own catalogue in the place of the whole one. */
  #ownMessages(): BunPlugin {
    return {
      name: "cache-stats-messages",
      setup: (build) => {
        build.onResolve({ filter: /^@\/i18n$/ }, () => ({ path: `${this.#root}/src/cache-stats/messages.ts` }));
      },
    };
  }

  async bundle(): Promise<void> {
    const result = await Bun.build({
      entrypoints: [`${this.#root}/cache-stats/index.html`],
      outdir: this.#out,
      root: `${this.#root}/cache-stats`,
      publicPath: Place.Public,
      target: "browser",
      external: ["/assets/slop-sans-*"],
      ...production,
      plugins: [this.#ownMessages(), tailwind],
      throw: false,
    });
    if (!result.success) throw new AggregateError(result.logs, "bundling the cache's stats page failed");
  }

  /** The font under /stats/, or none named when the build was given none. */
  async fonts(): Promise<void> {
    for (const name of new Bun.Glob("assets/*.css").scanSync(this.#out)) {
      const css = await Bun.file(`${this.#out}/${name}`).text();
      const placed = this.#fonts
        ? css.replaceAll("/assets/slop-sans", `${Place.Public}assets/slop-sans`)
        : css.replace(/@font-face\s*\{[^}]*slop-sans[^}]*\}/g, "");
      await Bun.write(`${this.#out}/${name}`, placed);
    }
    if (!this.#fonts) return;
    for (const name of new Bun.Glob("*").scanSync(this.#fonts)) {
      await Bun.write(`${this.#out}/assets/${name}`, Bun.file(`${this.#fonts}/${name}`));
    }
  }

  async pack(): Promise<void> {
    const files = [...new Bun.Glob("**/*.{html,js,css}").scanSync(this.#out)];
    await Promise.all(files.map(async (name) => {
      const bytes = await Bun.file(`${this.#out}/${name}`).bytes();
      const packed = Bun.gzipSync(bytes, { level: 9 });
      await Bun.write(`${this.#out}/${name}.gz`, packed);
      console.log(`${name}: ${bytes.length} bytes, ${packed.length} packed`);
    }));
  }
}

const asked = Bun.argv.indexOf("--outdir");
const out = asked > 0 ? Bun.argv[asked + 1]! : `${import.meta.dirname}/../${Place.Out}`;
await Bun.$`rm -rf ${out}`;
const build = new CacheStatsBuild(out);
await build.bundle();
await build.fonts();
await build.pack();
