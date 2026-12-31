import { expect, test } from "bun:test";
import { WorkspaceMembers } from "./workspace-members.ts";

const root = '[workspace]\nmembers = [\n  "backend",\n  "backend/plugins/*",\n]\nexclude = ["tests/fixture"]\ndefault-members = ["other"]\n';

test("the members are the paths listed, with a * for one folder", () => {
  const members = WorkspaceMembers.read(root);
  expect(members.has("backend")).toBe(true);
  expect(members.has("backend/plugins/look")).toBe(true);
  expect(members.has("backend/plugins/look/deep")).toBe(false);
  expect(members.has("other")).toBe(false);
});

test("an excluded crate is no member, and is known", () => {
  const members = WorkspaceMembers.read(root);
  expect(members.has("tests/fixture")).toBe(false);
  expect(members.excludes("tests/fixture")).toBe(true);
  expect(members.excludes("backend")).toBe(false);
});

test("a manifest without a workspace has no members", () => {
  expect(WorkspaceMembers.read('[package]\nname = "a"\n').has("a")).toBe(false);
});
