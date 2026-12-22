/* Waiting for an element's own animations, and those inside it, to end. */
import type { Locator } from 'playwright';

/** A click or a measurement taken mid-animation lands on a moving target. */
export function settled(target: Locator): Promise<unknown> {
  return target.evaluate((el) =>
    Promise.all(el.getAnimations({ subtree: true }).map((a) => a.finished.catch(() => null))),
  );
}
