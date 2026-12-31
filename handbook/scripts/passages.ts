/* The handbook as the box's own AI reads it: one JSON file per language with
 * every page's sections as short passages and their addresses. The rules that
 * pick the passages for a question are in backend/handbook-core.
 *
 *   bun scripts/passages.ts build build/passages     (after `bun run build`) */
import {parts, sectionsOf} from './passages/markdown';

enum Passage {
  /** The most letters one passage holds, some 200 tokens. */
  Letters = 700,
}

export type Page = {title: string; path: string; passages: {heading: string; id: string; text: string}[]};

const root = `${import.meta.dir}/..`;
const translated = (lang: string) => `${root}/i18n/${lang}/docusaurus-plugin-content-docs/current`;

/** A line of a page's front matter. */
function front(source: string, name: string): string | undefined {
  const value = new RegExp(`^---\\n[\\s\\S]*?^${name}:\\s*(.+?)\\s*$[\\s\\S]*?^---`, 'm').exec(source)?.[1];
  return value?.replace(/^(["'])(.*)\1$/, '$2');
}

/** Where a page is, below the handbook's base, as scripts/check-links.ts has it. */
function pathOf(file: string, source: string): string {
  const own = file.replace(/\.mdx?$/, '').replace(/(^|\/)index$/, '');
  const path = (front(source, 'slug') ?? own).replace(/^\/|\/$/g, '');
  return path === '' ? '' : `${path}/`;
}

/** Every page of the handbook in one language. */
export async function pagesIn(lang: string): Promise<Page[]> {
  const docs = lang === 'en' ? `${root}/docs` : translated(lang);
  const files = await Array.fromAsync(new Bun.Glob('**/*.{md,mdx}').scan(docs));
  return Promise.all(
    files.sort().map(async (file) => {
      const source = await Bun.file(`${docs}/${file}`).text();
      const passages = sectionsOf(source).flatMap(({heading, id, text}) =>
        parts(text, Passage.Letters).map((part) => ({heading, id, text: part})),
      );
      return {
        title: front(source, 'title') ?? file,
        path: (lang === 'en' ? '' : `${lang}/`) + pathOf(file, source),
        passages,
      };
    }),
  );
}

/** A built page. The public site keeps `/` for its landing page and has the
 * handbook's first page at `/welcome/` (docusaurus.config.ts). */
async function builtPage(built: string, path: string): Promise<string | null> {
  const read = (folder: string) => Bun.file(`${built}/${folder}index.html`).text().catch(() => null);
  const first = path === '' || path === 'sk/' || path === 'de/';
  return (first ? await read(`${path}welcome/`) : null) ?? read(path);
}

/** The addresses in `pages` that the built site does not have. */
async function astray(built: string, pages: Page[]): Promise<string[]> {
  const found = await Promise.all(
    pages.map(async (page) => {
      const html = await builtPage(built, page.path);
      if (html === null) return [`/${page.path}`];
      const ids = new Set([...html.matchAll(/\sid=(?:"([^"]*)"|([^\s">]+))/g)].map((id) => id[1] ?? id[2]));
      return page.passages.filter(({id}) => id !== '' && !ids.has(id)).map(({id}) => `/${page.path}#${id}`);
    }),
  );
  return [...new Set(found.flat())];
}

if (import.meta.main) {
  const [built, into] = Bun.argv.slice(2);
  if (built === undefined || into === undefined) throw new Error('usage: bun scripts/passages.ts <the built site> <folder to write into>');
  for (const lang of ['en', 'sk', 'de']) {
    const pages = await pagesIn(lang);
    const lost = await astray(built, pages);
    if (lost.length > 0) throw new Error(`the built handbook has no ${lost.join(', ')}`);
    await Bun.write(`${into}/${lang}.json`, JSON.stringify({pages}));
    console.log(`${lang}: ${pages.length} pages, ${pages.flatMap((page) => page.passages).length} passages`);
  }
}
