/* The pictures of nix/tests/setup-desktop-browser.ts: a step by day and by
 * night, and a motion frame by frame with its animations frozen. */

export class Camera {
  constructor(readonly out: string) {}

  shot = (page, name: string) => page.screenshot({ path: `${this.out}/${name}.png`, timeout: 300000 });

  /* One step of the setup, by day and by night, once its wipe has played. */
  looks = async (page, name: string) => {
    await page.waitForTimeout(2500);
    for (const colorScheme of ['light', 'dark']) {
      await page.emulateMedia({ colorScheme });
      await page.waitForTimeout(800);
      await this.shot(page, `${name}-${colorScheme}`);
    }
    await page.emulateMedia({ colorScheme: 'light' });
  };

  /* Freeze the page's clock of animations; what starts after this waits at 0. */
  freeze = async (context, page) => {
    const cdp = await context.newCDPSession(page);
    await cdp.send('Animation.enable');
    await cdp.send('Animation.setPlaybackRate', { playbackRate: 0 });
    await page.evaluate(() => {
      window.__before = new Set(document.getAnimations());
    });
    return cdp;
  };

  /* Each animation started since `freeze` moved to each time, and photographed. */
  frames = async (page, name: string, times: number[]) => {
    for (const ms of times) {
      const count = await page.evaluate((time) => {
        const fresh = document.getAnimations().filter((a) => !window.__before.has(a) && a.effect?.getComputedTiming().iterations !== Infinity);
        for (const a of fresh) a.currentTime = time;
        return fresh.length;
      }, ms);
      if (ms === 0) console.error(`${name}: ${count} animations`);
      await this.shot(page, `${name}-${String(ms).padStart(3, '0')}ms`);
    }
  };

  /* Let the frozen animations end, and the clock run again. */
  thaw = async (cdp, page) => {
    await page.evaluate(() => {
      for (const a of document.getAnimations()) {
        if (!window.__before.has(a) && a.effect?.getComputedTiming().iterations !== Infinity) a.finish();
      }
    });
    await cdp.send('Animation.setPlaybackRate', { playbackRate: 1 });
  };
}
