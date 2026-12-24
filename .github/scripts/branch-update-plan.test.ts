import { expect, test } from "bun:test";
import { UpdatePlanner, Verdict, type PullFacts, type PullSummary } from "./branch-update-plan.ts";

class Fixtures {
  static pull(number: number, head: string, base = "main", extra: Partial<PullSummary> = {}): PullSummary {
    return { number, head, base, draft: false, held: false, fork: false, ...extra };
  }

  static facts(extra: Partial<PullFacts> = {}): PullFacts {
    return { draft: false, held: false, fork: false, behindBy: 3, mergeable: true, checksRunning: false, ...extra };
  }
}

test("stacks are updated from the bottom up, whatever their numbers", () => {
  const planner = new UpdatePlanner([
    Fixtures.pull(30, "top", "middle"),
    Fixtures.pull(10, "middle", "bottom"),
    Fixtures.pull(20, "bottom"),
    Fixtures.pull(5, "alone"),
  ]);
  expect(planner.bottomUp().map((p) => p.number)).toEqual([5, 20, 10, 30]);
});

test("a fork's branch name never makes another pull request look stacked", () => {
  const planner = new UpdatePlanner([Fixtures.pull(2, "feature", "feature"), Fixtures.pull(1, "feature", "main", { fork: true })]);
  expect(planner.stackDepth(planner.bottomUp()[1])).toBe(0);
});

test("a cycle of bases ends instead of looping", () => {
  const planner = new UpdatePlanner([Fixtures.pull(1, "a", "b"), Fixtures.pull(2, "b", "a")]);
  expect(planner.stackDepth(planner.bottomUp()[0])).toBe(1);
});

test("only a clean, idle, behind branch is updated", () => {
  const planner = new UpdatePlanner([]);
  expect(planner.verdictFor(Fixtures.facts())).toBe(Verdict.Update);
  expect(planner.verdictFor(Fixtures.facts({ draft: true }))).toBe(Verdict.Draft);
  expect(planner.verdictFor(Fixtures.facts({ held: true }))).toBe(Verdict.Held);
  expect(planner.verdictFor(Fixtures.facts({ fork: true }))).toBe(Verdict.Fork);
  expect(planner.verdictFor(Fixtures.facts({ behindBy: 0, mergeable: false }))).toBe(Verdict.UpToDate);
  expect(planner.verdictFor(Fixtures.facts({ mergeable: false, checksRunning: true }))).toBe(Verdict.Conflict);
  expect(planner.verdictFor(Fixtures.facts({ mergeable: null }))).toBe(Verdict.Unknown);
  expect(planner.verdictFor(Fixtures.facts({ checksRunning: true }))).toBe(Verdict.ChecksRunning);
});

test("a running check holds the update until it finishes or is stuck", () => {
  const planner = new UpdatePlanner([]);
  const now = new Date("2026-12-15T12:00:00Z");
  expect(planner.isCheckRunning({ status: "completed", started_at: "2026-12-15T11:59:00Z" }, now)).toBe(false);
  expect(planner.isCheckRunning({ status: "in_progress", started_at: "2026-12-15T09:00:00Z" }, now)).toBe(true);
  expect(planner.isCheckRunning({ status: "queued", started_at: null }, now)).toBe(true);
  expect(planner.isCheckRunning({ status: "in_progress", started_at: "2026-12-15T04:00:00Z" }, now)).toBe(false);
});

test("the merge subject is one the history scrub leaves alone", () => {
  const planner = new UpdatePlanner([]);
  const subject = planner.mergeMessage("main");
  expect(subject).toBe("Merge branch 'main'");
  expect(/^(Merge (?:remote-tracking )?branch '[^']+') into claude\/\S+$/m.test(subject)).toBe(false);
});

test("the conflict comment carries the marker that stops a second one", () => {
  const planner = new UpdatePlanner([]);
  const body = planner.conflictComment("main", "abc123");
  expect(body).toContain(planner.conflictMarker("abc123"));
  expect(body).not.toContain("—");
});
