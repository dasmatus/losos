import { expect, test } from "bun:test";
import { Version, VersionRange } from "./version-range.ts";

test.each([
  ["1.9", "1.10", -1],
  ["2.44-94", "2.44", 0],
  ["v3.8.3", "3.8.3", 0],
  ["10.6rc1", "10.6", -1],
  ["10.6p2", "10.6", 1],
  ["10.6p2", "10.7", -1],
  ["1.9.17p1", "1.9.17p2", -1],
])("%s against %s", (one, other, order) => {
  expect(Math.sign(new Version(one).compare(new Version(other)))).toBe(order);
});

test("a range with no upper end holds nothing", () => {
  expect(new VersionRange({ from: "1.0" }).holds("1.5")).toBe(false);
});

test("bounds count as their names say", () => {
  const range = new VersionRange({ after: "1.0", upTo: "2.0" });
  expect(["1.0", "1.1", "2.0", "2.0.1"].map((version) => range.holds(version))).toEqual([false, true, true, false]);
});
