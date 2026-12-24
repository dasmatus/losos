/* Videos and sounds in LosOS Chat (src/chat/playable.tsx): a small one comes
 * with the room, a large one, one of no stated size and one that lied wait
 * for a press. The homeserver is chat-homeserver.ts with four messages
 * added to the Holiday room. Pictures go to $LOSOS_SHOTS/chat-media. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { chatBox, Id, sync } from './chat-homeserver.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
await context.addInitScript(() => ['losos-tour', 'losos-tour:matus'].forEach((key) => localStorage.setItem(key, 'seen')));
const page = await context.newPage();
await chatBox(page);

const MiB = 1024 * 1024;
const files = [
  { name: 'short.ogg', msgtype: 'm.audio', size: 20_000, real: 20_000 },
  { name: 'holiday.mp4', msgtype: 'm.video', size: 80 * MiB, real: 30_000 },
  { name: 'unsaid.ogg', msgtype: 'm.audio', size: undefined, real: 30_000 },
  { name: 'lied.ogg', msgtype: 'm.audio', size: 1000, real: 5 * MiB },
];
interface Synced {
  rooms: { join: Record<string, { timeline: { events: object[] } }> };
}
await page.route('**/_matrix/client/*/sync*', async (route: Route) => {
  if (new URL(route.request().url()).searchParams.get('since') !== null) return route.fallback();
  const events = files.map(({ name, msgtype, size }, index) => ({
    type: 'm.room.message',
    sender: Id.Eva,
    event_id: `$m${index}`,
    origin_server_ts: Date.UTC(2026, 11, 2, 9, index),
    content: { msgtype, body: name, url: `mxc://mattbox.local/file${index}`, info: { mimetype: msgtype === 'm.video' ? 'video/mp4' : 'audio/ogg', ...(size === undefined ? {} : { size }) } },
  }));
  const body = structuredClone(sync) as Synced;
  body.rooms.join[Id.Holiday]?.timeline.events.push(...events);
  await route.fulfill({ json: body });
});
const asked: string[] = [];
await page.route('**/_matrix/client/v1/media/download/**', async (route) => {
  const file = files.find((_, index) => new URL(route.request().url()).pathname.endsWith(`/file${index}`));
  asked.push(file?.name ?? '?');
  await route.fulfill({ body: 'x'.repeat(file?.real ?? 0), contentType: 'audio/ogg' });
});

await page.goto(`${origin}/chat/#/room/${encodeURIComponent(Id.Holiday)}`);
const waiting = page.locator('[data-media-waiting]');
await waiting.nth(2).waitFor({ timeout: 30_000 });

await check('only what is small, by its own bytes, is fetched with the room', async () => {
  await page.locator('audio').waitFor({ state: 'attached' });
  assert.equal(await page.locator('audio, video').count(), 1);
  assert.deepEqual(asked.toSorted(), ['lied.ogg', 'short.ogg']);
  const names = await waiting.evaluateAll((cards) => cards.map((card) => card.getAttribute('aria-label')));
  assert.deepEqual(names, ['Play holiday.mp4, 80.0 MB', 'Play unsaid.ogg, audio/ogg', 'Play lied.ogg, audio/ogg']);
  if (Bun.env.LOSOS_SHOTS) await page.screenshot({ path: `${Bun.env.LOSOS_SHOTS}/chat-media/after.png` });
});

await check('a press fetches it and puts the player there', async () => {
  await waiting.filter({ hasText: 'holiday.mp4' }).click();
  await page.locator('video').waitFor({ state: 'attached' });
  await waiting.filter({ hasText: 'lied.ogg' }).click();
  await page.locator('audio').nth(1).waitFor({ state: 'attached' });
  assert.equal(await waiting.count(), 1);
  assert.equal(asked.filter((name) => name === 'holiday.mp4').length, 1);
});

await browser.close();
await close();
finish();
