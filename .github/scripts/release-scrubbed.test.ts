import { expect, test } from "bun:test";
import { Scrubbed } from "./release-scrubbed.ts";

/** Main is a, b, c, d; "old" is a commit a rewrite replaced. */
const scrubbed = new Scrubbed((older, newer) => {
  const main = ["a", "b", "c", "d"];
  return main.includes(older) && main.indexOf(older) <= main.indexOf(newer);
});

test("a scrub of the commit, or of a later one, is enough while main moves on", () => {
  expect(scrubbed.covering("b", "d", ["b"])).toBe("b");
  expect(scrubbed.covering("b", "d", ["c", "a"])).toBe("c");
});

test("main's newest commit waits for its own scrub", () => {
  expect(scrubbed.covering("d", "d", ["c", "b"])).toBeUndefined();
  expect(scrubbed.covering("d", "d", ["d"])).toBe("d");
});

test("a scrub of an older commit or of a replaced one does not count", () => {
  expect(scrubbed.covering("c", "d", ["a", "b"])).toBeUndefined();
  expect(scrubbed.covering("a", "d", ["old"])).toBeUndefined();
  expect(scrubbed.covering("a", "d", [])).toBeUndefined();
});
