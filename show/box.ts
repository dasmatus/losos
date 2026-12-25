#!/usr/bin/env bun
/* A stand-in for a box on machines that cannot run one, for pictures of the
 * LosOS app: the built web UI, the recorded answers of
 * lososd and LosOS Cloud, and files over WebDAV out of a folder.
 *
 *   bun show/box.ts <port> <dist> <folder> [page]
 *
 * With CLOUD_URL and LOSOSD_URL set it asks those and records the answers. */
import { Glob } from 'bun';

const [port, dist, root, start = '/cloud/'] = Bun.argv.slice(2);
const files = '/remote.php/dav/files/matus/';
const record = `${import.meta.dir}/answers.json`;
type Answer = { status: number; type: string; body: string };
const answers: Record<string, Answer> = (await Bun.file(record).exists()) ? await Bun.file(record).json() : {};
const pages = ['cloud', 'kb', 'wiki', 'chat', 'manage', 'install'];

/* The page does what a person would: closes the tours and the notices, turns
 * syncing on, then opens the files. */
const script = `<script>
for (const name of ['losos-tour', 'losos-tour:matus', 'losos-tour:cloud']) localStorage.setItem(name, 'seen');
localStorage.setItem('losos-theme', 'dark');
localStorage.setItem('losos-mesh-notice', 'dismissed');
localStorage.setItem('losos.installOffer.dismissed', '1');
localStorage.setItem('losos.installOffer.trustDismissed', '1');
const at = '[data-losos-app-action=sync-on]';
const press = () => {
  if (sessionStorage.getItem('pressed')) return;
  const button = document.querySelector(at);
  if (button) { button.click(); sessionStorage.setItem('pressed', '1'); return; }
  [...document.querySelectorAll('[data-slot=bottom-nav] button')].at(-1)?.click();
  setTimeout(() => { document.querySelector(at)?.click(); sessionStorage.setItem('pressed', '1'); }, 1500);
};
setTimeout(press, 5000);
const go = ${JSON.stringify(start)};
if (location.pathname === '/' && go !== '/') setTimeout(() => location.assign(go), 14000);
</script>`;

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
  const kind = (await file.exists())
    ? `<d:resourcetype/><d:getcontentlength>${file.size}</d:getcontentlength><d:getlastmodified>${new Date(file.lastModified).toUTCString()}</d:getlastmodified>`
    : '<d:resourcetype><d:collection/></d:resourcetype>';
  const href = files + path.split('/').map(encodeURIComponent).join('/');
  return `<d:response><d:href>${href}</d:href><d:propstat><d:prop>${kind}<d:getetag>"${await etag(path)}"</d:getetag><oc:id>1demo</oc:id></d:prop></d:propstat></d:response>`;
}

async function dav(req: Request, path: string): Promise<Response> {
  const at = `${root}/${path}`;
  const file = Bun.file(at);
  if (req.method === 'PROPFIND') {
    const all = [await entry(path)];
    for await (const name of new Glob('*').scan({ cwd: at, onlyFiles: false })) {
      all.push(await entry(path ? `${path.replace(/\/$/, '')}/${name}` : name));
    }
    const body = `<d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">${all.join('')}</d:multistatus>`;
    return new Response(body, { status: 207 });
  }
  if (req.method === 'GET') {
    if (!(await file.exists())) return new Response('', { status: 404 });
    return new Response(file, { headers: { ETag: `"${await etag(path)}"` } });
  }
  if (req.method === 'PUT') await Bun.write(at, await req.arrayBuffer());
  return new Response(null, { status: 201, headers: { ETag: `"${await etag(path)}"` } });
}

/* What syncing signs in with: this box takes any password. */
const signIn = { cloud: { user: 'matus', appPassword: 'demo', path: files }, repos: null };

/* LosOS Login, as far as the app's own `losos` asks it on Linux. */
function login(origin: string, path: string): Response {
  if (path === '/auth/api/oidc/device-authorization') {
    const at = `${origin}/auth/consent/openid/device-authorization`;
    return Response.json({
      device_code: 'one', user_code: 'WDJBMJHT', verification_uri: at,
      verification_uri_complete: `${at}?user_code=WDJBMJHT`, expires_in: 600, interval: 1,
    });
  }
  if (path === '/auth/api/oidc/token') {
    return Response.json({ access_token: 'one', refresh_token: 'two', expires_in: 36000, token_type: 'bearer' });
  }
  if (path.startsWith('/auth/api/')) return new Response('', { status: 404 });
  const headers = { 'Content-Type': 'text/html', 'Set-Cookie': 'losos_session=demo; Path=/; HttpOnly' };
  return new Response('<body style="background:#06090d">', { headers });
}

async function service(req: Request, url: URL, from?: string): Promise<Response> {
  const asked = await req.text();
  if (asked.includes('deviceBackups')) return Response.json({ data: { deviceBackups: signIn } });
  const key = `${req.method} ${url.pathname}${url.search} ${asked}`;
  if (from) {
    const reply = await fetch(from + url.pathname + url.search, {
      method: req.method,
      headers: { 'Content-Type': 'application/json', 'X-Losos-Cloud-User': 'matus', 'X-Losos-Cloud-Name': 'Matus', 'Remote-User': 'matus', 'Sec-Fetch-Site': 'same-origin' },
      body: asked || undefined,
    });
    const bytes = Buffer.from(await reply.arrayBuffer());
    answers[key] = { status: reply.status, type: reply.headers.get('content-type') ?? '', body: bytes.toString('base64') };
    await Bun.write(record, JSON.stringify(answers, null, 1));
  }
  const had = answers[key];
  if (!had) {
    console.log('no answer recorded for', key);
    return Response.json({});
  }
  return new Response(Buffer.from(had.body, 'base64'), { status: had.status, headers: { 'Content-Type': had.type } });
}

async function page(path: string): Promise<Response> {
  const file = Bun.file(`${dist}${path}`);
  if (!path.endsWith('/') && !path.endsWith('.html') && (await file.exists())) return new Response(file);
  const own = pages.find((name) => path.startsWith(`/${name}/`));
  const html = (await Bun.file(`${dist}/${own ? `${own}/` : ''}index.html`).text()).replace('<head>', `<head>${script}`);
  const headers = new Headers({ 'Content-Type': 'text/html; charset=utf-8' });
  headers.append('Set-Cookie', 'losos_session=demo; Path=/; HttpOnly');
  return new Response(html, { headers });
}

Bun.serve({
  hostname: '0.0.0.0',
  tls: Bun.env.BOX_CERT ? { cert: Bun.file(Bun.env.BOX_CERT), key: Bun.file(`${Bun.env.BOX_KEY}`) } : undefined,
  port: Number(port),
  async fetch(req) {
    const url = new URL(req.url);
    const path = decodeURIComponent(url.pathname);
    console.log(req.method, path, req.headers.get('user-agent')?.match(/LosOSApp.*/)?.[0] ?? '');
    if (path.startsWith(files)) return dav(req, path.slice(files.length));
    if (path === '/api/setup/claim') return Response.json({ claimed: true, ready: true, waitingFor: null });
    if (path.startsWith('/cloud/api')) return service(req, url, Bun.env.CLOUD_URL);
    if (path.startsWith('/api/')) return service(req, url, Bun.env.LOSOSD_URL);
    if (path.startsWith('/auth/')) return login(url.origin, path);
    if (/^\/(repos|office|calls)\/api|^\/sw\.js/.test(path)) return new Response('', { status: 404 });
    return page(path);
  },
});
console.log(`a stand-in box on port ${port}`);
