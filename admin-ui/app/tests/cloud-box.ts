/* What a box answers the pages of LosOS Cloud, for the tests that walk
 * through them on top of answerWalk (walk-box.ts), each answer as late. */
import type { Page } from 'playwright';

const file = (id: number, path: string, more: object = {}) => ({
  id, path, name: path.slice(path.lastIndexOf('/') + 1), dir: false, size: 600, mtime: 1_700_000_000, etag: `e${id}`, mime: '', favorite: false, ...more,
});

const holiday = file(20, 'Holiday', { dir: true });
const folders: Record<string, object[]> = {
  '': [holiday, file(7, 'Plans.md', { mime: 'text/markdown' }), file(23, 'Letter.md', { mime: 'text/markdown' })],
  Holiday: [file(21, 'Holiday/Beach.jpg', { mime: 'image/jpeg' }), file(22, 'Holiday/Alps', { dir: true })],
  'Holiday/Alps': [file(24, 'Holiday/Alps/Hut.txt', { mime: 'text/plain' })],
};
const note = { id: 5, path: 'Home.md', size: 9, mtime: 1, etag: 'a', title: null, aliases: [], tags: [], links: [], private: false };
const photo = {
  id: 21, path: 'Holiday/Beach.jpg', name: 'Beach.jpg', mime: 'image/jpeg', mtime: 1_700_000_000, size: 600, etag: 'e21', people: [],
  taken: '2026-06-08T10:12:31', camera: null, lens: null, lat: null, lon: null, width: 40, height: 30,
};

function folderOf(url: URL): object {
  const path = url.searchParams.get('path') ?? '';
  return { folder: file(1, path, { dir: true }), entries: folders[path] ?? [] };
}

const byId = (url: URL) => Object.values(folders).flat().find((f) => (f as { id: number }).id === Number(url.pathname.split('/').pop())) ?? {};
const text = {
  name: 'Letter.md', owner: 'matus', ownerAddress: null, box: 'mattbox', perm: 'edit', remote: false, linked: null,
  me: { name: 'Matus', address: 'matus@mattbox.home.arpa' },
};

/* The later of two that match wins, as with page.route. */
const answers: [string, object | ((url: URL) => object)][] = [
  ['**/cloud/api/me', { login: 'matus', name: 'Matus', email: '', used: 10, free: 90, product: 'LosOS Cloud' }],
  ['**/cloud/api/files?**', folderOf],
  ['**/cloud/api/files/by-id/*', byId],
  ['**/cloud/api/collab/doc?**', text],
  ['**/cloud/api/office/types', { extensions: [] }],
  ['**/cloud/api/mesh/incoming', []],
  ['**/cloud/api/mesh/box', { name: 'mattbox', me: 'matus@mattbox.home.arpa' }],
  ['**/cloud/api/files/favorites', { entries: [file(23, 'Letter.md', { favorite: true })] }],
  ['**/cloud/api/files/search?**', { entries: [file(24, 'Holiday/Alps/Hut.txt')] }],
  ['**/cloud/api/photos', { photos: [photo], people: [], index: { total: 1, done: 1, faces: false, last: 1 } }],
  ['**/cloud/api/trash', { days: 30, entries: [{ id: 9, name: 'Old.txt', original: 'Old.txt', dir: false, size: 4, deleted: 1_700_000_000 }] }],
  ['**/cloud/api/devices', { devices: [{ id: 1, name: 'Laptop', created: 1_700_000_000, lastUsed: 1_700_000_000 }] }],
  ['**/cloud/api/notes/vault**', { root: 'Notes', name: 'Notes', folderId: 7, notes: [note], canvases: [], files: [], folders: [] }],
];

export async function answerCloud(page: Page, late: number): Promise<void> {
  for (const [path, body] of answers) {
    await page.route(path, async (route) => {
      await Bun.sleep(late);
      const answer = typeof body === 'function' ? body(new URL(route.request().url())) : body;
      await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(answer) }).catch(() => {});
    });
  }
}
