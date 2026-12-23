import {Acts} from './acts';
import {Casting} from './cast';
import {here, moving} from './sheet';
import {company, home} from './tracks';
import {moved} from './twins';

/** A landing page's HTML, with the parts its scenes move numbered, and the
 * stylesheet that moves them. */
export type Lander = {page: string; sheet: string; html: string; css: string};

/** The numbers the stylesheets animate; only a registered one can move. */
const late = ['fish-x', 'fish-y', 'turn', 'climb', 'back', 'rolled', 'floor', 'close'];
const early = ['raw', 'at', 'opened', 'air', 'dive', 'crossed', 'been-out', 'been-in', 'beat', 'today'];

const registered = [...early, ...late, ...late.map((name) => `to-${name}`)]
  .map((name) => `@property --${name}{syntax:"<number>";inherits:true;initial-value:0}`)
  .join('');

/** The stylesheets under css/ each page takes, for the still page and for
 * the moving one, and what is worked out for the latter. */
const plans = [
  {
    page: 'index.html',
    still: ['still'],
    sheet: 'home.css',
    parts: ['river', 'spray', 'leap', 'logo', 'leaving', 'hint', 'screens', 'closing'],
    tracks: home,
  },
  {
    page: 'companies/index.html',
    sheet: 'companies.css',
    still: [],
    parts: ['tower', 'days', 'hint'],
    tracks: company,
  },
];

/** Stops the build when a page no longer has a scene or a part that its
 * stylesheet moves, which would otherwise just stand still. */
function matched(page: string, html: string, css: string): void {
  for (const [, kind, name] of css.matchAll(/\[data-(part|scene)='([\w-]+)'\]/g)) {
    if (!html.includes(`data-${kind}="${name}"`)) throw new Error(`no-js: ${page} has no data-${kind}="${name}"`);
  }
}

export function landers(outDir: string, built: string): Promise<Lander[]> {
  const twin = moved(built);
  return Promise.all(
    plans.map(async ({page, sheet, still, parts, tracks}) => {
      const casting = new Casting();
      const html = casting.read(await Bun.file(`${outDir}/${page}`).text());
      const read = (names: string[]): Promise<string[]> =>
        Promise.all(names.map((name) => here(`css/${name}.css`).text()));
      const [drive, own, first] = await Promise.all([read(['drive']), read(parts), read(still)]);
      matched(page, html, [...own, ...first].join('\n'));
      const rules = moving(twin, ...drive, ...own, ...tracks(), ...new Acts(casting.scenes).rules);
      const gone = '[data-no-js]{display:none}noscript:has(>[data-no-js]){display:contents}';
      const css = [registered, gone, ...first, rules].join('\n');
      return {page, sheet, html, css};
    }),
  );
}
