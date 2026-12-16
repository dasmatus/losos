/* The AI route's loader (use-ai-route.ts `retryingLoader`): a failed
 * /api/ai read answers null and is asked again next time, and a good answer
 * is kept, so a box that was still starting does not hide AI until reload.
 *
 *   bun tests/ai-route-retry.unit.ts
 */

import assert from "./assert.ts";

const { retryingLoader } = await import("../src/ai/on-device/use-ai-route.ts");

let calls = 0;
const load = retryingLoader(() => (++calls === 1 ? Promise.reject(new Error("down")) : Promise.resolve("up")));
assert.equal(await load(), null);
assert.equal(await load(), "up");
assert.equal(await load(), "up");
assert.equal(calls, 2);

console.log("ai-route-retry unit tests passed: 1");
