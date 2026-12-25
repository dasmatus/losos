/* Films of the browser checks. With LOSOS_VIDEO_DIR set, every context that
 * launch() makes records its pages, and each page's film is saved as
 * <dir>/<check file>/<n>-<check>.webm, named after the check that opened
 * it. Without it nothing is recorded. CI sets it and uploads the folder,
 * so a red run can be watched step by step. */

import type { Browser, BrowserContext, BrowserContextOptions, Page } from 'playwright';

class Films {
  readonly #root: string | undefined = Bun.env.LOSOS_VIDEO_DIR || undefined;
  readonly #file: string = (Bun.main.split('/').pop() ?? 'check').replace(/\.[^.]+$/, '');
  readonly #saving: Promise<void>[] = [];
  readonly #films: { video: string; check: string }[] = [];
  readonly #failed = new Set<string>();
  get failed() { return this.#failed; }
  #check = 'setup';
  get check() { return this.#check; }
  set check(value: string) { this.#check = value; }
  #count = 0;

  /* The context's options with recording turned on, unless the check set
   * its own recordVideo or nothing is to be recorded. */
  options(options?: BrowserContextOptions): BrowserContextOptions | undefined {
    if (this.#root === undefined || options?.recordVideo !== undefined) return options;
    return { ...options, recordVideo: { dir: `${this.#root}/.raw` } };
  }

  watch(context: BrowserContext): void {
    if (this.#root !== undefined) context.on('page', (page) => this.keep(page));
  }

  keep(page: Page): void {
    const video = page.video();
    if (this.#root === undefined || video === null) return;
    this.#count += 1;
    const slug = this.#check.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 60);
    const name = `${String(this.#count).padStart(2, '0')}-${slug}.webm`;
    const path = `${this.#root}/${this.#file}/${name}`;
    this.#films.push({ video: name, check: this.#check });
    // saveAs waits for the page to close; a film that cannot be saved must
    // not fail the check it filmed.
    this.#saving.push(
      video
        .saveAs(path)
        .then(() => video.delete())
        .catch((e: Error) => console.log(`  film ${path} not saved: ${e.message}`)),
    );
  }

  /* A film is finished only when its context closes, so closing the browser
   * closes every context first, waits for the films to be saved and lists
   * them with their checks' outcome in index.json, which CI's summary reads. */
  finishOnClose(browser: Browser): void {
    if (this.#root === undefined) return;
    const close = browser.close.bind(browser);
    browser.close = async (options) => {
      await Promise.all(browser.contexts().map((context) => context.close().catch(() => {})));
      await Promise.all(this.#saving);
      const index = this.#films.map((film) => ({ ...film, failed: this.#failed.has(film.check) }));
      await Bun.write(`${this.#root}/${this.#file}/index.json`, JSON.stringify(index, null, 2));
      await close(options);
    };
  }
}

export const films = new Films();
