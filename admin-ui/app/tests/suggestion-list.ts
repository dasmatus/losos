/* The list of suggestions of an editor, as a browser test reads it and types
 * for it. */

import type { Page } from 'playwright';
import assert from './assert.ts';

/** How long a list may take: far more than it does. */
const soon = { timeout: 5000 };

export const editor = (page: Page) => page.locator('.cm-content');
export const list = (page: Page) => page.locator('.cm-tooltip-autocomplete, .paper-code-list');
export const names = (page: Page) => list(page).locator('.cm-completionLabel, li:not(:has(.cm-completionLabel)) > span').allTextContents();

/** Types over everything, one key at a time, as a person does. */
async function type(page: Page, words: string): Promise<void> {
  // An open list covers the text.
  await editor(page).focus();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
  await page.keyboard.type(words, { delay: 15 });
}

/** The first name offered after `words`. */
export async function offered(page: Page, words: string, first: string): Promise<void> {
  await type(page, words);
  await list(page).getByText(first, { exact: true }).first().waitFor(soon);
}

/** A list would be there well within this time. */
export async function nothing(page: Page, words: string): Promise<void> {
  await type(page, words);
  await page.waitForTimeout(400);
  assert.equal(await list(page).count(), 0, words);
}
