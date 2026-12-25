import { expect, test } from "bun:test";
import { TagRestartPlan, type TagRun } from "./moved-tag-plan.ts";

class Fixtures {
  static run(id: number, workflow: number, extra: Partial<TagRun> = {}): TagRun {
    return { id, workflow, status: "queued", tag: "v0.9.0", name: `workflow ${workflow}`, ...extra };
  }

  static ids(runs: TagRun[]): number[] {
    return new TagRestartPlan(runs, "v0.9.0").unfinished().map((run) => run.id);
  }
}

test("a waiting and a started run of the moved tag are both started again", () => {
  expect(Fixtures.ids([Fixtures.run(1, 10), Fixtures.run(2, 11, { status: "in_progress" })])).toEqual([1, 2]);
});

test("a run that ended is left alone, so old tags build nothing again", () => {
  expect(Fixtures.ids([Fixtures.run(1, 10, { status: "completed" })])).toEqual([]);
});

test("main's run of the same commit is not the tag's", () => {
  expect(Fixtures.ids([Fixtures.run(1, 10, { tag: "main" }), Fixtures.run(2, 10)])).toEqual([2]);
});

test("a workflow is started once, however many of its runs wait", () => {
  expect(Fixtures.ids([Fixtures.run(1, 10), Fixtures.run(2, 10)])).toEqual([1]);
});
