/* What fingers do to a picture in its frame (src/lib/pinch.ts): two zoom it
 * about the point between them, one moves it only once it is enlarged, and
 * no edge of it ever comes inside the frame.
 *
 *   bun tests/pinch.unit.ts
 */

import assert from './assert.ts';
import { Pinch, Zoom } from '../src/lib/pinch.ts';

const frame = { width: 400, height: 300 };
let passed = 0;
const check = (name: string, fn: () => void) => {
  fn();
  passed++;
  console.log(`  ok   ${name}`);
};
const enlarged = () => {
  const pinch = new Pinch();
  pinch.hold([{ x: 150, y: 150 }, { x: 250, y: 150 }]);
  assert.ok(pinch.move([{ x: 100, y: 150 }, { x: 300, y: 150 }], frame));
  return pinch;
};

check('two fingers enlarge it about the point between them', () => {
  assert.deepEqual(enlarged().placed, { scale: 2, x: -200, y: -150 });
});
check('it is never smaller than its frame, nor larger than five times', () => {
  const pinch = enlarged();
  pinch.hold([{ x: 0, y: 0 }, { x: 400, y: 0 }]);
  pinch.move([{ x: 199, y: 0 }, { x: 201, y: 0 }], frame);
  assert.deepEqual([pinch.placed.scale, Math.abs(pinch.placed.x), Math.abs(pinch.placed.y)], [1, 0, 0]);
  pinch.hold([{ x: 199, y: 0 }, { x: 201, y: 0 }]);
  pinch.move([{ x: 0, y: 0 }, { x: 400, y: 0 }], frame);
  assert.equal(pinch.placed.scale, Zoom.Largest);
});
check('one finger is the page\'s while the picture fits, and moves it when enlarged', () => {
  const fitted = new Pinch();
  fitted.hold([{ x: 10, y: 10 }]);
  assert.ok(!fitted.move([{ x: 90, y: 90 }], frame));
  const pinch = enlarged();
  pinch.hold([{ x: 100, y: 100 }]);
  assert.ok(pinch.move([{ x: 150, y: 120 }], frame));
  assert.deepEqual(pinch.placed, { scale: 2, x: -150, y: -130 });
  pinch.move([{ x: 900, y: 900 }], frame);
  assert.deepEqual([Math.abs(pinch.placed.x), Math.abs(pinch.placed.y)], [0, 0]);
});
check('two quick taps enlarge it there, and two more fit it again', () => {
  const pinch = new Pinch();
  const tap = (time: number, x = 0) => {
    pinch.hold([{ x, y: 0 }]);
    return pinch.release({ x, y: 0 }, time, frame);
  };
  assert.deepEqual([tap(0), tap(1000), tap(1100, 200), tap(3000)], [false, false, false, false]);
  assert.ok(tap(3200) && pinch.placed.scale === Zoom.Tapped);
  assert.ok(!tap(3300) && tap(3400) && !pinch.enlarged);
});
check('a finger that moved, or was one of two, is no tap', () => {
  const pinch = enlarged();
  pinch.hold([{ x: 300, y: 150 }]);
  assert.ok(!pinch.release({ x: 300, y: 150 }, 0, frame));
  pinch.hold([{ x: 300, y: 150 }]);
  assert.ok(!pinch.release({ x: 300, y: 150 }, 100, frame));
  pinch.hold([{ x: 300, y: 150 }]);
  pinch.move([{ x: 200, y: 150 }], frame);
  assert.ok(!pinch.release({ x: 200, y: 150 }, 200, frame));
});

console.log(`${passed} checks passed`);
