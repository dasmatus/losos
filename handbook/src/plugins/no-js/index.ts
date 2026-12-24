import type {Plugin} from '@docusaurus/types';
import {landers, type Lander} from './landers';
import {pictures} from './pictures';
import {here, moving} from './sheet';
import {everywhere} from './tracks';
import {frame} from './twins';

/** Gives a browser without JavaScript what a script does elsewhere: the
 * sidebar's colours and rail on every page, and, on the public site, the
 * landing pages' motion. It runs after the site is built and writes
 * stylesheets that only a <noscript> asks for (docs/development.md). */
export default function noJs(_: unknown, {landing}: {landing: boolean}): Plugin {
  return {
    name: 'hb-no-js',
    async postBuild({outDir, baseUrl}) {
      const [main] = await Array.fromAsync(new Bun.Glob('assets/css/styles.*.css').scan(outDir));
      const built = await Bun.file(`${outDir}/${main}`).text();
      const files = new Map<string, Uint8Array | string>([['pages.css', frame(built)]]);
      const pages = new Map<string, Lander>();
      if (landing) {
        for (const lander of await landers(outDir, built)) {
          pages.set(lander.page, lander);
          files.set(lander.sheet, lander.css);
        }
        for (const [name, picture] of pictures()) files.set(name, picture);
        files.set('coho-swim.webp', await here('../../components/lander/coho-swim.webp').bytes());
        files.set('pages.css', `${frame(built)}\n${moving(await here('css/pages.css').text(), ...everywhere())}`);
      }
      const mark = Bun.hash([...files.values()].map((file) => Bun.hash(file)).join(' ')).toString(36);
      const folder = `assets/no-js-${mark}`;
      for (const [name, file] of files) await Bun.write(`${outDir}/${folder}/${name}`, file);
      for await (const page of new Bun.Glob('**/*.html').scan(outDir)) {
        const lander = pages.get(page);
        const sheets = lander ? ['pages.css', lander.sheet] : ['pages.css'];
        const links = sheets.map((sheet) => `<link rel="stylesheet" href="${baseUrl}${folder}/${sheet}">`).join('');
        const html = lander?.html ?? (await Bun.file(`${outDir}/${page}`).text());
        await Bun.write(`${outDir}/${page}`, html.replace('</head>', () => `<noscript>${links}</noscript></head>`));
      }
    },
  };
}
