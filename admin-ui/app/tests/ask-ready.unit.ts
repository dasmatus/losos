/* How Chat learns whether the box has calls (src/calls/ask-ready.ts): a box
 * that is too slow to answer is asked again, one that answers is not.
 *
 *   bun tests/ask-ready.unit.ts
 */

import assert from './assert.ts';
import { askReady } from '../src/calls/ask-ready.ts';

/** A box whose call service fails so many times before it answers. */
class SlowBox {
  private asked = 0;
  private readonly failures: number;
  private readonly calls: boolean;

  constructor(failures: number, calls: boolean) {
    this.failures = failures;
    this.calls = calls;
  }

  readonly answer = (): Promise<boolean> => {
    this.asked += 1;
    return this.asked <= this.failures ? Promise.reject(new Error('408')) : Promise.resolve(this.calls);
  };

  times(): number {
    return this.asked;
  }
}

const slow = new SlowBox(2, true);
const ready = await new Promise<boolean>((resolve) => {
  askReady(resolve, slow.answer, 1);
});
assert.equal(ready, true);
assert.equal(slow.times(), 3, 'asked until it answered');

const without = new SlowBox(0, false);
const answers: boolean[] = [];
askReady((has) => answers.push(has), without.answer, 1);
await Bun.sleep(20);
assert.deepEqual(answers, [false]);
assert.equal(without.times(), 1, 'a box without calls is asked once');

const closed = new SlowBox(100, true);
const stop = askReady(() => undefined, closed.answer, 5);
await Bun.sleep(1);
stop();
await Bun.sleep(30);
assert.equal(closed.times(), 1, 'a page that closed asks no more');

console.log('ask-ready: ok');
