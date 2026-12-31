/* The room an arrow takes (src/lab/canvas/arrow-box.ts): a curve that bends
 * past its ends, a straight line and one with right angles. */

import assert from './assert.ts';
import { arrowBox } from '../src/lab/canvas/arrow-box.ts';
import type { ArrowEdge } from '../src/lab/core.ts';

function boxOf(path: string) {
  return arrowBox({ id: 'e', fromNode: 'a', toNode: 'b', path, labelAt: [0, 0], heads: [] } as unknown as ArrowEdge);
}

const curve = boxOf('M600 300 C600 500 0 500 0 300');
assert.deepStrictEqual([curve.x, curve.y, curve.width], [0, 300, 600]);
assert.ok(Math.abs(curve.height - 150) < 0.5, `the curve bends 150 below its ends, not ${curve.height}`);
assert.deepStrictEqual(boxOf('M10 20 L-30 60'), { x: -30, y: 20, width: 40, height: 40 });
assert.deepStrictEqual(boxOf('M0 0 L0 90 L50 90 L50 10'), { x: 0, y: 0, width: 50, height: 90 });
console.log('ok - the room an arrow takes');
