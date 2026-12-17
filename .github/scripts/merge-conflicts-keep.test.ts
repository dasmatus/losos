import { expect, test } from "bun:test";
import { AddedNames } from "./merge-conflicts-keep.ts";

const names = new AddedNames();

test("a test either side added to a && chain must survive", () => {
  const base = "bun a.ts && bun b.ts";
  const ours = "bun a.ts && bun b.ts && bun mine.ts";
  const theirs = "bun a.ts && bun theirs.ts && bun b.ts";
  expect(names.lost(base, ours, theirs, "bun a.ts && bun theirs.ts && bun b.ts")).toEqual(["mine.ts"]);
  expect(names.lost(base, ours, theirs, "bun a.ts && bun theirs.ts && bun b.ts && bun mine.ts")).toEqual([]);
});

test("bare numbers may change on both sides", () => {
  expect(names.lost('{"a": 1}', '{"a": 2}', '{"a": 3}', '{"a": 4}')).toEqual([]);
});

test("a name only the ancestor had may go", () => {
  expect(names.lost("old_name()", "new_name()", "old_name(); x()", "new_name(); x()")).toEqual([]);
});
