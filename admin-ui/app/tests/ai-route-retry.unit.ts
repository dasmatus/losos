/* The AI route (route.ts) and its loader (use-ai-route.ts `retryingLoader`): a failed
 * /api/ai read answers null and is asked again next time, and a good answer
 * is kept, so a box that was still starting does not hide AI until reload.
 *
 *   bun tests/ai-route-retry.unit.ts
 */

import assert from "./assert.ts";

const { retryingLoader } = await import("../src/ai/use-ai-route.ts");

let calls = 0;
const load = retryingLoader(() => (++calls === 1 ? Promise.reject(new Error("down")) : Promise.resolve("up")));
assert.equal(await load(), null);
assert.equal(await load(), "up");
assert.equal(await load(), "up");
assert.equal(calls, 2);

// Every feature answers on the box or not at all: there is no device side.
const { route } = await import("../src/ai/route.ts");
assert.equal(route({ aiOn: true, featureOn: true, boxReady: true }), "box");
assert.equal(route({ aiOn: true, featureOn: true, boxReady: false }), "off");
assert.equal(route({ aiOn: false, featureOn: true, boxReady: true }), "off");
assert.equal(route({ aiOn: true, featureOn: false, boxReady: true }), "off");

console.log("ai-route-retry unit tests passed: 2");
