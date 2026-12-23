/* Draws src/components/lander/coho-swim.webp, 24 pictures of one beat of the
 * salmon's tail, four to a row: what a browser without scripts plays in
 * place of fish.ts. Run it again when fish.ts or coho.webp changes:
 *
 *   bun scripts/swim-sheet.ts   (CHROMIUM names a browser that is not Playwright's own) */
import {chromium} from 'playwright';

const lander = `${import.meta.dir}/../src/components/lander`;
const entry = `import {Fish} from '${lander}/fish.ts';
globalThis.sheet = async (photo) => {
  const sheet = Object.assign(document.createElement('canvas'), {width: 2560, height: 1800});
  const fish = new Fish(Object.assign(document.createElement('canvas'), {width: 640, height: 300}), photo);
  await fish.photo.decode();
  for (let frame = 0; frame < 24; frame++) {
    fish.swum = (frame / 24) * Math.PI * 2;
    fish.draw();
    sheet.getContext('2d').drawImage(fish.canvas, (frame % 4) * 640, Math.floor(frame / 4) * 300);
  }
  return sheet.toDataURL('image/webp', 0.82);
};`;
const work = `${import.meta.dir}/swim-sheet.entry.ts`;
await Bun.write(work, entry);
const built = await Bun.build({entrypoints: [work], target: 'browser'});
await Bun.file(work).delete();
const browser = await chromium.launch({executablePath: Bun.env.CHROMIUM});
const page = await browser.newPage();
await page.addScriptTag({content: await built.outputs[0].text(), type: 'module'});
const photo = `data:image/webp;base64,${(await Bun.file(`${lander}/coho.webp`).bytes()).toBase64()}`;
const drawn: string = await page.evaluate((source) => (globalThis as never as {sheet: (photo: string) => Promise<string>}).sheet(source), photo);
await browser.close();
await Bun.write(`${lander}/coho-swim.webp`, Uint8Array.fromBase64(drawn.split(',')[1]));
