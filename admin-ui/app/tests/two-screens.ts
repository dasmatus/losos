/* A computer with a laptop's screen and a bigger one, for the checks of
 * presenting (present.browser.ts). Headless Chromium has one screen, so
 * the page is told of two; full screen itself is the browser's own. */

import type { BrowserContext } from 'playwright';

/** `follows`: the browser puts a window on the screen it is asked for, as
 * everywhere but under Wayland. */
export async function twoScreens(context: BrowserContext, { follows }: { follows: boolean }): Promise<void> {
  await context.addInitScript((moves) => {
    const screenOf = (label: string, left: number, width: number, height: number) => ({
      label,
      isInternal: false,
      isPrimary: label === 'eDP-1',
      left,
      top: 0,
      width,
      height,
      availLeft: left,
      availTop: 0,
      availWidth: width,
      availHeight: height,
      devicePixelRatio: 1,
    });
    const laptop = screenOf('eDP-1', 0, 1920, 1080);
    const monitor = screenOf('HDMI-A-1', 1920, 2560, 1440);
    const seen = { screens: [laptop, monitor], currentScreen: laptop };
    Object.defineProperty(screen, 'isExtended', { get: () => true });
    Object.assign(window, { getScreenDetails: async () => seen, __asked: [] as string[] });
    const native = Element.prototype.requestFullscreen;
    Element.prototype.requestFullscreen = function (options) {
      const wanted = (options as { screen?: typeof laptop } | undefined)?.screen;
      if (wanted !== undefined) (window as unknown as { __asked: string[] }).__asked.push(wanted.label);
      if (wanted !== undefined && moves) seen.currentScreen = wanted;
      return native.call(this);
    };
  }, follows);
}
