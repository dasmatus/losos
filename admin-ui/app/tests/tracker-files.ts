/* The comments and files of an issue stood in for the tracker checks, the
 * way backend/src/forge/tracker/api.rs and api/files.rs answer. */

import type { Page } from 'playwright';
import { stash } from './harness.ts';
import { json } from './tracker-page.ts';
import { detail, now } from './tracker-model.ts';
import type { Model } from './tracker-types.ts';

export interface Talk {
  comments: string[];
  /** Each file as it arrived: its name and how many bytes. */
  files: { name: string; size: number }[];
  /** Answers the next comment with a refusal. */
  refuse: boolean;
}

export async function talk(page: Page, m: Model, key: string): Promise<Talk> {
  const said: Talk = { comments: [], files: [], refuse: false };
  const issue = m.issues.find((one) => one.key === key)!;
  const comment = (body: string, id: number) => ({ id, author: 'notshared', body, created: now(), updated: now() });
  await page.route(`**/repos/api/v1/tracker/issues/${key}`, (route) =>
    json(route, 200, { ...detail(m, issue), comments: said.comments.map((body, at) => comment(body, at + 1)) }),
  );
  await page.route(`**/repos/api/v1/tracker/issues/${key}/comments`, (route) => {
    if (said.refuse) return json(route, 500, { message: 'The box is busy.' });
    const body = route.request().postDataJSON().body as string;
    said.comments.push(body);
    return json(route, 201, comment(body, said.comments.length));
  });
  await page.route('**/repos/api/v1/tracker/projects/BT/files?*', (route) => {
    const name = new URL(route.request().url()).searchParams.get('name') ?? '';
    said.files.push({ name, size: route.request().postDataBuffer()?.length ?? 0 });
    return json(route, 201, { uuid: `f${said.files.length}`, name, size: 1 });
  });
  const picture = await stash('salmon.png', Uint8Array.fromBase64(Dot.Png));
  await page.route('**/repos/api/v1/tracker/files/**', (route) => route.fulfill({ path: picture, contentType: 'image/png' }));
  return said;
}

/** One pixel. */
enum Dot {
  Png = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==',
}

/** A microphone that hums, for a browser with none. */
export async function hum(page: Page): Promise<void> {
  await page.evaluate(() => {
    navigator.mediaDevices.getUserMedia = async () => {
      const context = new AudioContext();
      const tone = context.createOscillator();
      const out = context.createMediaStreamDestination();
      tone.connect(out);
      tone.start();
      return out.stream;
    };
  });
}
