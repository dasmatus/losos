/* Pictures for the profile checks: a photo drawn in the browser and stashed
 * as a file the page can pick, and a PNG's size read back from its bytes. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { stash } from './harness.ts';

/* A photo the page can pick: a PNG drawn in the browser itself, wider than
 * tall, red on the left and blue on the right. */
export async function photo(page: Page, width: number, height: number): Promise<string> {
  const base64 = await page.evaluate(
    async ([w, h]: [number, number]) => {
      const canvas = new OffscreenCanvas(w, h);
      const ctx = canvas.getContext('2d')!;
      ctx.fillStyle = '#c81e1e';
      ctx.fillRect(0, 0, w / 2, h);
      ctx.fillStyle = '#1e1ec8';
      ctx.fillRect(w / 2, 0, w / 2, h);
      const blob = await canvas.convertToBlob({ type: 'image/png' });
      const bytes = new Uint8Array(await blob.arrayBuffer());
      let s = '';
      for (const b of bytes) s += String.fromCharCode(b);
      return btoa(s);
    },
    [width, height] as [number, number],
  );
  return stash('holiday.png', Uint8Array.fromBase64(base64));
}

/* PNG width and height from the IHDR chunk. */
export function pngSize(bytes: Uint8Array): [number, number] {
  assert.equal(new TextDecoder('latin1').decode(bytes.subarray(1, 4)), 'PNG', 'not a PNG');
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  return [view.getUint32(16), view.getUint32(20)];
}
