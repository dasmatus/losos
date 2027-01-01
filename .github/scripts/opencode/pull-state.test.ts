import { expect, test } from "bun:test";
import { PullState, type Check, type Note, type Remark } from "./pull-state.ts";

const check = (name: string, conclusion: string | null, status = "completed"): Check => ({ id: 1, name, status, conclusion, app: { slug: "github-actions" } });
const review = (association: string, at: string, body = "Use the option."): Remark => ({ body, author_association: association, submitted_at: at });
const note = (body: string, login = "github-actions[bot]"): Note => ({ body, user: { login }, created_at: "2027-01-01T00:00:00Z" });
const state = (checks: Check[], remarks: Remark[] = [], notes: Note[] = [], main: string[] = []): PullState =>
  new PullState("abc", checks, new Set(main), remarks, notes);

test("a red check is work once every check has settled", () => {
  expect(state([check("rust: clippy", "failure")]).ready()).toBe(true);
  expect(state([check("rust: clippy", "failure"), check("nix", null, "in_progress")]).ready()).toBe(false);
  expect(state([check("rust: clippy", "success"), check("nix", "cancelled")]).ready()).toBe(false);
});

test("a check red on main, the signed proof and the summary are not its work", () => {
  expect(state([check("nix: ui", "failure")], [], [], ["nix: ui"]).ready()).toBe(false);
  expect(state([check("hooks: signed proof the git hooks ran", "failure"), check("result: every job", "failure")]).ready()).toBe(false);
});

test("only a maintainer's review counts, and at once", () => {
  const running = [check("nix", null, "in_progress")];
  expect(state(running, [review("OWNER", "2027-01-02T00:00:00Z")]).ready()).toBe(true);
  expect(state(running, [review("NONE", "2027-01-02T00:00:00Z")]).ready()).toBe(false);
  expect(state(running, [review("OWNER", "2027-01-02T00:00:00Z", "")]).ready()).toBe(false);
});

test("a round is recorded: the same commit and the same review are not taken twice", () => {
  const red = [check("rust: clippy", "failure")];
  const first = state(red, [review("OWNER", "2027-01-02T00:00:00Z")]);
  const after = state(red, [review("OWNER", "2027-01-02T00:00:00Z")], [note(first.marker())]);
  expect(after.ready()).toBe(false);
  expect(state(red, [], [note(first.marker(), "stranger")]).ready()).toBe(true);
  const none = state(red).marker();
  expect(state(red, [review("OWNER", "2027-01-02T00:00:00Z")], [note(none)]).asked()).toHaveLength(1);
});

test("five rounds are the most", () => {
  const rounds = [1, 2, 3, 4, 5].map((at) => note(`<!-- opencode-babysit: sha${at} - -->`));
  expect(state([check("rust: clippy", "failure")], [], rounds).ready()).toBe(false);
  expect(state([check("rust: clippy", "failure")], [], rounds.slice(1)).last()).toBe(true);
});
