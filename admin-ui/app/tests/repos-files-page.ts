/* The Files changed tab in a browser, for repos-files.browser.ts. */

import type { Browser, Page } from 'playwright';
import type { FileDiff } from '../src/repos/diff/file.ts';
import assert from './assert.ts';
import { answerFiles, fixtureFiles } from './repos-files-fixtures.ts';

export interface Opening {
  files?: readonly FileDiff[];
  lines?: object[];
  hash?: string;
  width?: number;
  dark?: boolean;
  locale?: string;
}

/** The Files changed tab, as a person's browser would open it. */
export class FilesPage {
  readonly #page: Page;
  readonly #errors: string[] = [];
  readonly #pictures: string[] = [];
  readonly #wrote: unknown[] = [];

  constructor(page: Page) {
    this.#page = page;
  }

  async show(address: string, files: readonly FileDiff[], lines: object[]): Promise<void> {
    this.#page.on('pageerror', (error) => this.#errors.push(String(error)));
    await answerFiles(this.#page, files, lines, this.#pictures, this.#wrote);
    await this.#page.goto(address);
    await this.#page.locator('[data-file-diff]').first().waitFor();
  }

  get page(): Page {
    return this.#page;
  }

  get pictures(): string[] {
    return this.#pictures;
  }

  get wrote(): unknown[] {
    return this.#wrote;
  }

  file(name: string) {
    return this.#page.locator(`[data-file-diff="${name}"]`);
  }

  async shot(name: string): Promise<void> {
    if (Bun.env.GIT_SHOTS) await this.#page.screenshot({ path: `${Bun.env.GIT_SHOTS}/${name}.png` });
  }

  async close(): Promise<void> {
    assert.deepEqual(this.#errors, [], `page errors: ${this.#errors.join('\n')}`);
    const wide = await this.#page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    assert.ok(wide <= 0, `the page scrolls sideways by ${wide}px`);
    await this.#page.close();
  }
}

/** Opens it at each width, in each language, light and dark. */
export class FilesPages {
  readonly #browser: Browser;
  readonly #origin: string;

  constructor(browser: Browser, origin: string) {
    this.#browser = browser;
    this.#origin = origin;
  }

  async open({ files = fixtureFiles(), lines = [], hash = '', width = 1280, dark = false, locale = 'en-US' }: Opening = {}): Promise<FilesPage> {
    const colorScheme = dark ? 'dark' : 'light';
    const page = await this.#browser.newPage({ viewport: { width, height: 900 }, deviceScaleFactor: Bun.env.GIT_SHOTS ? 2 : 1, colorScheme, locale });
    const opened = new FilesPage(page);
    await opened.show(`${this.#origin}/repos/notshared/notes/pulls/3/files${hash}`, files, lines);
    return opened;
  }
}
