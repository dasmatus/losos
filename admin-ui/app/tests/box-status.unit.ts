import assert from "./assert.ts";
import { displayBoxName, healthDot, healthWord, isAddress } from "../src/lib/box-status.ts";

assert.equal(isAddress("192.168.12.34"), true);
assert.equal(isAddress("::1"), true);
assert.equal(isAddress("mattbox.local"), false);
assert.equal(isAddress("mattbox"), false);
assert.equal(isAddress("localhost"), false);

assert.equal(displayBoxName("mattbox", "192.168.12.34"), "mattbox");
assert.equal(displayBoxName("  mattbox  ", "127.0.0.1"), "mattbox");
assert.equal(displayBoxName("", "192.168.12.34"), "");
assert.equal(displayBoxName(null, "mattbox.local"), "mattbox");
assert.equal(displayBoxName(undefined, "Kitchen.Local"), "Kitchen");
assert.equal(displayBoxName("", "kitchen"), "kitchen");
assert.equal(displayBoxName("", ""), "");

assert.equal(healthDot("ok"), "ok");
assert.equal(healthDot("down"), "crit");
assert.equal(healthDot("unknown"), "pending");
assert.equal(healthWord("ok"), "home.header.answering");
assert.equal(healthWord("down"), "home.header.notAnswering");
assert.equal(healthWord("unknown"), "home.header.checking");

console.log("ok");
