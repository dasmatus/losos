import { test, expect } from "bun:test";
import { decide, newestTag, readVersion, versionSort, withVersion } from "./sync-version.ts";

test("tags sort by number, not by text", () => {
  expect(versionSort(["v0.9.0", "v0.10.0", "v0.6.1", "v1.0.0", "v0.6"])).toEqual([
    "v0.6",
    "v0.6.1",
    "v0.9.0",
    "v0.10.0",
    "v1.0.0",
  ]);
});

test("the newest release tag comes out of ls-remote's lines", () => {
  const refs = [
    "aaaa\trefs/tags/v0.6.1",
    "bbbb\trefs/tags/v0.7.0",
    "cccc\trefs/tags/v0.7.0-rc.1",
    "dddd\trefs/tags/vendor",
    "",
  ].join("\n");
  expect(newestTag(refs)).toBe("v0.7.0");
  expect(newestTag("")).toBe("");
});

test("version.nix keeps its comment and loses only its value", () => {
  const text = '# The LosOS release this tree is.\n"v0.6.1"\n';
  expect(readVersion(text)).toBe("v0.6.1");
  expect(withVersion(text, "v0.7.0")).toBe('# The LosOS release this tree is.\n"v0.7.0"\n');
});

test("a file behind the newest tag moves; one at or ahead of it stays", () => {
  expect(decide("v0.6.1", "v0.7.0")).toBe("move");
  expect(decide("", "v0.7.0")).toBe("move");
  expect(decide("v0.7.0", "v0.7.0")).toBe("keep");
  expect(decide("v0.8.0", "v0.7.0")).toBe("keep");
  expect(decide("v0.6.1", "")).toBe("keep");
});
