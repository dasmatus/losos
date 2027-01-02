import { expect, test } from "bun:test";
import { ReleaseTag } from "./release-tag.ts";

const release = new ReleaseTag("v1.1.0");

test("the tag is the tree's version, or a release candidate of it", () => {
  expect(release.for("")).toBe("v1.1.0");
  expect(release.for("1.1.0")).toBe("v1.1.0");
  expect(release.for("v1.1.0")).toBe("v1.1.0");
  expect(release.for("1.1.0-rc.1")).toBe("v1.1.0-rc.1");
});

test("another version is refused, with the command that moves the tree", () => {
  expect(() => release.for("1.2.0")).toThrow("stamp-version.ts v1.2.0");
  expect(() => release.for("1.2.0-rc.1")).toThrow("stamp-version.ts v1.2.0 ");
  expect(() => release.for("1.1.01")).toThrow("says v1.1.0");
  expect(() => release.for("next")).toThrow("not a version");
});
