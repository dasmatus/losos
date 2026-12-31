/* The LosOS app inside Telegram in Chromium, for the telegram*.browser.ts
 * checks: a stand-in for Telegram's bridge that keeps what a page posts, and
 * boxes that answer at their own addresses. No Telegram is involved.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each screen there. */

import type { BrowserContext, Page } from 'playwright';

const shots = Bun.env.LOSOS_SHOTS;

export interface Posted {
  event: string;
  data: Record<string, unknown>;
}

/** A Telegram's web view: its bridge is on every page `bridged` matches. */
export async function telegram(context: BrowserContext, bridged = ''): Promise<Posted[]> {
  const posted: Posted[] = [];
  await context.exposeBinding('__post', (_, event: string, data: string) => {
    posted.push({ event, data: JSON.parse(data) as Posted['data'] });
  });
  await context.addInitScript((prefix) => {
    if (!location.href.startsWith(prefix)) return;
    const w = window as unknown as { __post: (event: string, data: string) => void; TelegramWebviewProxy: unknown };
    w.TelegramWebviewProxy = { postEvent: (event: string, data: string) => w.__post(event, data) };
  }, bridged);
  return posted;
}

/** What Telegram for Android tells a page. */
export const tell = (page: Page, event: string) =>
  page.evaluate((name) => {
    (window as unknown as { Telegram: { WebView: { receiveEvent: (event: string) => void } } }).Telegram.WebView.receiveEvent(name);
  }, event);

/** The fragment Telegram opens a Mini App with, the person's data in it. */
export function fragment(start = ''): string {
  const said = new URLSearchParams({
    tgWebAppData: 'user=%7B%22id%22%3A42%2C%22first_name%22%3A%22Jana%22%7D&hash=00',
    tgWebAppVersion: '9.0',
    tgWebAppPlatform: 'android',
    ...(start === '' ? {} : { tgWebAppStartParam: start }),
  });
  return `#${said}`;
}

export const shoot = async (page: Page, name: string) => {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png`, animations: 'disabled' });
};
