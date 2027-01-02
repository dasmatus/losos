import { expect, test } from "bun:test";
import { ReleaseNotes } from "./release-notes.ts";

const notes = new ReleaseNotes("o/r");
const release = (tag_name: string, more = {}) => ({ tag_name, draft: false, prerelease: false, ...more });

test("the list starts at the newest public, stable release", () => {
  const releases = [release("v1.2.0"), release("v1.1.0", { draft: true }), release("v1.1.0-rc.1", { prerelease: true }), release("cache-2"), release("v1.0.0"), release("v0.9.1")];
  expect(ReleaseNotes.previous(releases, "v1.2.0")).toBe("v1.0.0");
  expect(ReleaseNotes.previous([release("v1.0.0")], "v1.0.0")).toBeUndefined();
});

test("each pull request is one line, newest first, with its link", () => {
  expect(notes.body("v1.0.0", "v1.1.0", ["feat: one (#1)", "chore(deps): refresh the lockfiles", "fix: two (#2)"], [])).toBe(
    "## What's Changed\n* fix: two in https://github.com/o/r/pull/2\n* feat: one in https://github.com/o/r/pull/1\n\n**Full Changelog**: https://github.com/o/r/compare/v1.0.0...v1.1.0",
  );
});

test("a pull request the last release had is left out, though its commit was rewritten", () => {
  const body = notes.body("v1.0.0", "v1.1.0", ["feat: one (#1)", "fix: two (#2)"], ["feat: one (#1)"]);
  expect(body).toContain("pull/2");
  expect(body).not.toContain("pull/1\n");
});

test("with no pull request only the comparison is left", () => {
  expect(notes.body("v1.0.0", "v1.1.0", ["chore: nothing"], [])).toBe("**Full Changelog**: https://github.com/o/r/compare/v1.0.0...v1.1.0");
});
