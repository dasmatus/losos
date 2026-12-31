/* LosOS Cloud in memory for the Diagrams checks: a folder with a diagram, a
 * note and a picture, ETags that change on every write, ifMatch and ifNew as
 * the real API checks them, and packed diagrams. A packed file is kept as
 * JSON here; backend/tests/cloud_http/diagram.rs checks the real one. */

import type { Page, Route } from 'playwright';
import { type CanvasDoc, json, obsidian } from './diagrams-page.ts';
import { stash } from './harness.ts';

export interface Inside {
  name: string;
  mime: string;
  data: string;
}

export interface Packed {
  document: string;
  media: Inside[];
}

interface Put {
  path: string | null;
  ifMatch: string | null;
  ifNew: string | null;
  pack: boolean;
  from: string | null;
}

/** A 2×2 red PNG in base64. */
export function redPng(): string {
  return 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAIAAAD91JpzAAAAEklEQVR4nGP4z8DAwMDAwMAAAA0AAf9Q2+8AAAAASUVORK5CYII=';
}

export function bytes(base64: string): Uint8Array {
  return Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
}

/** `document` packed as the box packs it: its pictures inside, renamed. */
function packed(document: string, media: Inside[], hasCat: boolean): Packed {
  const doc = JSON.parse(document) as CanvasDoc;
  const inside = [...media];
  for (const node of doc.nodes) {
    if (node.file !== 'cat.png' || !hasCat) continue;
    node.file = 'media/cat.png';
    if (!inside.some((one) => one.name === 'cat.png')) inside.push({ name: 'cat.png', mime: 'image/png', data: redPng() });
  }
  return { document: JSON.stringify(doc, null, 2), media: inside };
}

export function fakeCloud() {
  const files = new Map([
    ['Diagrams/plan.canvas', { text: JSON.stringify(obsidian()), etag: 'v1' }],
    ['Diagrams/notes.md', { text: '# notes', etag: 'n1' }],
    ['cat.png', { text: 'cat', etag: 'c1' }],
  ]);
  const puts: Put[] = [];
  let n = 1;
  const inside = (path: string | null) => (/\.canvasx$/.test(path ?? '') ? ((JSON.parse(files.get(path!)?.text ?? 'null') as Packed | null)?.media ?? []) : []);
  const entry = (path: string) => ({ id: 7, path, name: path.slice(path.lastIndexOf('/') + 1), dir: false, size: files.get(path)!.text.length, mtime: 0, etag: files.get(path)!.etag });
  const picture = async (route: Route, data: string) => route.fulfill({ status: 200, contentType: 'image/png', path: await stash('cat.png', bytes(data)) });

  const read = (route: Route, asked: URLSearchParams) => {
    const path = asked.get('path')!;
    const file = files.get(path);
    if (!file) return json(route, 404, { code: 'notFound' });
    if (path === 'cat.png') return picture(route, redPng());
    const body = asked.get('unpack') ? (JSON.parse(file.text) as Packed).document : file.text;
    return route.fulfill({ status: 200, contentType: 'text/plain', headers: { ETag: `"${file.etag}"` }, body });
  };
  const write = (route: Route, asked: URLSearchParams) => {
    const path = asked.get('path')!;
    const from = asked.get('from');
    const pack = asked.get('pack') !== null;
    puts.push({ path, ifMatch: asked.get('ifMatch'), ifNew: asked.get('ifNew'), pack, from });
    const there = files.get(path);
    if (asked.get('ifNew') && there) return json(route, 412, { code: 'exists' });
    if (asked.get('ifMatch') && there?.etag !== asked.get('ifMatch')) return json(route, 412, { code: 'changed' });
    const body = route.request().postData()!;
    const text = pack ? JSON.stringify(packed(body, inside(from ?? path), files.has('cat.png'))) : body;
    files.set(path, { text, etag: 'v' + ++n });
    return json(route, 200, entry(path));
  };

  const routes = async (page: Page) => {
    await page.route('**/cloud/api/me', (route) => json(route, 200, { login: 'matus', name: 'Matus' }));
    await page.route('**/cloud/api/collab/doc?*', (route) => json(route, 404, { code: 'notFound' }));
    await page.route('**/cloud/api/files?*', (route) => {
      const path = new URL(route.request().url()).searchParams.get('path') ?? '';
      const entries = path === '' ? [{ path: 'Diagrams', name: 'Diagrams', dir: true, size: 0, mtime: 0, etag: 'd' }] : [...files.keys()].filter((p) => p.startsWith(path + '/')).map(entry);
      return json(route, 200, { folder: { path }, entries });
    });
    await page.route('**/cloud/api/files/content?*', (route) => {
      const asked = new URL(route.request().url()).searchParams;
      return route.request().method() === 'GET' ? read(route, asked) : write(route, asked);
    });
    await page.route('**/cloud/api/files/pack', (route) => {
      const ask = route.request().postDataJSON() as Packed & { from?: string };
      const media = [...ask.media, ...inside(ask.from ?? null)];
      return route.fulfill({ status: 200, contentType: 'application/octet-stream', body: JSON.stringify(packed(ask.document, media, files.has('cat.png'))) });
    });
    await page.route('**/cloud/api/files/unpack', (route) => {
      const body = route.request().postData() ?? '';
      return body.startsWith('{') ? json(route, 200, JSON.parse(body)) : json(route, 400, { code: 'badBody' });
    });
    await page.route('**/cloud/api/office/media/7/*', (route) => {
      const name = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!);
      const found = [...files.keys()].flatMap(inside).find((one) => one.name === name);
      return found ? picture(route, found.data) : json(route, 404, { code: 'notFound' });
    });
  };
  return { files, puts, routes };
}
