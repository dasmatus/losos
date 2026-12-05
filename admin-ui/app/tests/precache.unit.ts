/* The service worker's precache list (precache.ts): the shells' static
 * imports, not lazy chunks, and the placeholders in sw.js stamped with it. */

import assert from './assert.ts';
import { mkdtemp, mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { references, resolveRef, shellPrecache, stampServiceWorker } from '../precache.ts';

const dir = await mkdtemp(`${tmpdir()}/losos-precache-`);
const write = async (path: string, text: string) => {
  await mkdir(`${dir}${path.slice(0, path.lastIndexOf('/'))}`, { recursive: true });
  await Bun.write(`${dir}${path}`, text);
};

await write(
  '/index.html',
  '<link rel="icon" href="/assets/logo-1.png"><script src="/theme-boot.js"></script>' +
    '<script type="module" src="/assets/main-1.js"></script><link rel="modulepreload" href="/assets/shared-1.js">',
);
await write('/cloud/index.html', '<script type="module" src="/assets/cloud-1.js"></script>');
await write('/assets/main-1.js', 'import{a}from"/assets/shared-1.js";import"./rel-1.js";const s=()=>import("/assets/lazy-1.js");');
await write('/assets/shared-1.js', 'export const a=1;');
await write('/assets/rel-1.js', 'import{b}from"./shared-1.js";');
await write('/assets/cloud-1.js', 'import"/assets/shared-1.js";');
await write('/assets/lazy-1.js', 'export default 1;');
await write('/theme-boot.js', '');
await write('/assets/logo-1.png', 'png');
await write('/offline.html', '');
await write('/manifest.webmanifest', '{}');

// resolveRef
assert.equal(resolveRef('/assets/main-1.js', './rel-1.js'), '/assets/rel-1.js');
assert.equal(resolveRef('/assets/main-1.js', '/assets/x.js'), '/assets/x.js');
assert.equal(resolveRef('/cloud/index.html', '../assets/x.js'), '/assets/x.js');

// references: static only
const refs = references('/assets/main-1.js', await Bun.file(`${dir}/assets/main-1.js`).text());
assert.deepEqual(refs.sort(), ['/assets/rel-1.js', '/assets/shared-1.js']);

const first = await shellPrecache(dir);
assert.deepEqual(first.files, [
  '/assets/cloud-1.js',
  '/assets/logo-1.png',
  '/assets/main-1.js',
  '/assets/rel-1.js',
  '/assets/shared-1.js',
  '/cloud/index.html',
  '/index.html',
  '/manifest.webmanifest',
  '/offline.html',
  '/theme-boot.js',
]);
assert.ok(!first.files.includes('/assets/lazy-1.js'), 'a lazy chunk is not precached');
assert.match(first.version, /^[0-9a-f]{16}$/);

// Same files, same version; a changed file, a new version.
assert.equal((await shellPrecache(dir)).version, first.version);
await write('/assets/shared-1.js', 'export const a=2;');
const changed = await shellPrecache(dir);
assert.notEqual(changed.version, first.version);

// Stamping
const sw = await Bun.file(`${import.meta.dirname}/../public/sw.js`).text();
const stamped = stampServiceWorker(sw, changed);
assert.ok(stamped.includes(`/* @losos-precache */ ${JSON.stringify(changed.files)};`));
assert.ok(stamped.includes(`/* @losos-version */ "${changed.version}";`));
assert.throws(() => stampServiceWorker('const X = 1;', changed), /placeholder/);

console.log('precache: ok');
