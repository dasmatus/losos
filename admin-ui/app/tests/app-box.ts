#!/usr/bin/env bun
/* A stand-in for a box, for the LosOS app on machines that cannot run one
 * (native-app.yml's Windows, macOS, Android and iOS runners): the built web
 * UI of dist/, a signed-in person, and LosOS Cloud's files over WebDAV out of
 * a real folder. No check reads its answers as a box's.
 *
 *   bun tests/app-box.ts <port> <folder> [action…]
 *
 * Each action is a button of the app (`sync-on`, `open-folder`) the page
 * presses as a person would, five seconds apart. */

import { Glob } from 'bun';
import { accountRoutes, person } from './app-account.ts';
import { bridgeFetch } from './graph-bridge.ts';

const [port, root, ...actions] = Bun.argv.slice(2);
if (!port || !root) throw new Error('usage: bun tests/app-box.ts <port> <folder> [action…]');
const files = '/remote.php/dav/files/matus/';

/* What the page does by itself: no tours, and the actions. */
const script = `<script>
for (const name of ['losos-tour', 'losos-tour:matus']) localStorage.setItem(name, 'seen');
const press = (name) => {
  const button = document.querySelector('[data-losos-app-action=' + name + ']');
  if (button) return button.click();
  // What has to do with syncing is on the page of the person's account.
  history.pushState({}, '', '/settings/account');
  dispatchEvent(new PopStateEvent('popstate'));
  setTimeout(() => document.querySelector('[data-losos-app-action=' + name + ']')?.click(), 2000);
};
${JSON.stringify(actions)}.forEach((name, at) => setTimeout(press, 5000 * (at + 1), name));
</script>`;

/* The newest change below a path is its ETag, as the box's changes on the
 * way up. */
async function etag(path: string): Promise<string> {
  const own = Bun.file(`${root}/${path}`);
  if (await own.exists()) return `${own.lastModified}-${own.size}`;
  let all = '';
  for await (const name of new Glob('**/*').scan({ cwd: `${root}/${path}`, onlyFiles: false })) {
    const file = Bun.file(`${root}/${path}/${name}`);
    all += `${name}:${(await file.exists()) ? `${file.lastModified}-${file.size}` : ''};`;
  }
  return Bun.hash(all).toString(16);
}

async function entry(path: string): Promise<string> {
  const file = Bun.file(`${root}/${path}`);
  const own = await file.exists();
  const kind = own
    ? `<d:resourcetype/><d:getcontentlength>${file.size}</d:getcontentlength><d:getlastmodified>${new Date(file.lastModified).toUTCString()}</d:getlastmodified>`
    : '<d:resourcetype><d:collection/></d:resourcetype>';
  const href = files + path.split('/').map(encodeURIComponent).join('/');
  return `<d:response><d:href>${href}</d:href><d:propstat><d:prop>${kind}<d:getetag>"${await etag(path)}"</d:getetag><oc:id>1demo</oc:id></d:prop></d:propstat></d:response>`;
}

async function list(path: string): Promise<Response> {
  const inside: string[] = [];
  for await (const name of new Glob('*').scan({ cwd: `${root}/${path}`, onlyFiles: false })) {
    inside.push(await entry(path ? `${path}/${name}` : name));
  }
  const body = `<d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">${await entry(path)}${inside.join('')}</d:multistatus>`;
  return new Response(body, { status: 207 });
}

async function dav(req: Request, path: string): Promise<Response> {
  if (req.method === 'PROPFIND') return list(path);
  const at = `${root}/${path}`;
  const file = Bun.file(at);
  if (req.method === 'GET') {
    return (await file.exists()) ? new Response(file, { headers: { ETag: `"${await etag(path)}"` } }) : new Response('', { status: 404 });
  }
  if (req.method === 'PUT') {
    await Bun.write(at, await req.arrayBuffer());
    return new Response(null, { status: 201, headers: { ETag: `"${await etag(path)}"` } });
  }
  if (req.method === 'MKCOL') await Bun.write(`${at}/.keep`, '');
  if (req.method === 'DELETE') await file.delete();
  return new Response(null, { status: 201 });
}

async function page(path: string): Promise<Response> {
  const file = Bun.file(`dist${path}`);
  if (path !== '/' && (await file.exists())) return new Response(file);
  const html = (await Bun.file('dist/index.html').text()).replace('<head>', `<head>${script}`);
  const headers = new Headers({ 'Content-Type': 'text/html; charset=utf-8' });
  headers.append('Set-Cookie', 'losos_session=demo; Path=/; HttpOnly');
  return new Response(html, { headers });
}

/* What the web UI asks for in GraphQL, answered from these few routes. */
const answers: Record<string, unknown> = {
  '/api/me': person,
  '/api/health': { ok: true, status: 'ok' },
  '/api/setup/claim': { claimed: true },
  ...accountRoutes,
};
const rest = async (at: string | URL | Request) => {
  const { pathname } = new URL(at instanceof Request ? at.url : String(at), 'http://box.test');
  return Response.json(answers[pathname] ?? {});
};
await bridgeFetch(rest as typeof fetch);

Bun.serve({
  hostname: '0.0.0.0',
  // The desktop app holds a box to its certificate, so it wants one.
  tls: Bun.env.BOX_CERT ? { cert: Bun.file(Bun.env.BOX_CERT), key: Bun.file(`${Bun.env.BOX_KEY}`) } : undefined,
  port: Number(port),
  async fetch(req) {
    const path = decodeURIComponent(new URL(req.url).pathname);
    console.log(req.method, path, req.headers.get('user-agent')?.match(/LosOSApp.*/)?.[0] ?? '');
    if (path.startsWith(files)) return dav(req, path.slice(files.length));
    if (answers[path]) return Response.json(answers[path]);
    if (path === '/api/graphql' && (await req.clone().text()).includes('deviceBackups')) {
      return Response.json({ data: { deviceBackups: { cloud: { user: 'matus', appPassword: 'demo', path: files } } } });
    }
    if (path === '/api/graphql') {
      return fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: await req.text() });
    }
    if (path.startsWith('/api/') || path.startsWith('/cloud/api')) return Response.json({});
    return page(path);
  },
});
console.log(`a stand-in box on port ${port}`);
