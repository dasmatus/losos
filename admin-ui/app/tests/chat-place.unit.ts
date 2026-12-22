/* Where chat is, as an address (src/chat/route.ts).
 *
 *   bun tests/chat-place.unit.ts
 */

import assert from "./assert.ts";
import { parsePlace, placeHash } from "../src/chat/route.ts";

const room = "!a/b:mattbox.local";
const thread = "$root/1";
assert.deepEqual(parsePlace(placeHash(room)), { room, thread: null });
assert.deepEqual(parsePlace(placeHash(room, thread)), { room, thread });
for (const hash of ["", "#", "#/room/", "#/super-duper-secure/contact/1", "#/room/%E0%A4%A"]) {
  assert.deepEqual(parsePlace(hash), { room: null, thread: null }, hash);
}

console.log("chat place: ok");
