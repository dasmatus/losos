import { expect, test } from "bun:test";
import { MinorRelease, type ReleaseFacts } from "./minor-release-plan.ts";

class Facts {
  /** Everything in place for v1.1.0, with what a test changes. */
  static with(change: Partial<ReleaseFacts> = {}): MinorRelease {
    return new MinorRelease({
      newestTag: "v1.0.0",
      unfinished: [],
      ci: { commit: "a".repeat(40), conclusion: "success" },
      treeVersion: "v1.1.0",
      scrubbed: true,
      releasing: false,
      ...change,
    });
  }
}

test("a refresh that passed CI on main becomes the next minor", () => {
  const release = Facts.with();
  expect(release.waitsFor()).toEqual([]);
  expect(release.version()).toBe("1.1.0");
  expect(release.commit()).toBe("a".repeat(40));
});

test("a patch release is followed by the next minor, and 1.9 by 1.10", () => {
  expect(Facts.with({ newestTag: "v1.1.3" }).version()).toBe("1.2.0");
  expect(Facts.with({ newestTag: "v1.9.0" }).version()).toBe("1.10.0");
});

test("it waits for the last release to be complete", () => {
  expect(Facts.with({ unfinished: ["losos-installer-v1.0.0.iso is not there yet"] }).waitsFor()).toEqual([
    "v1.0.0 is not complete: losos-installer-v1.0.0.iso is not there yet",
  ]);
});

test("it waits while CI on main is red or has not finished", () => {
  const red = { commit: "b".repeat(40), conclusion: "failure" };
  expect(Facts.with({ ci: red }).waitsFor()).toEqual([`CI is red on main at ${red.commit}`]);
  expect(Facts.with({ ci: undefined }).waitsFor()).toContain("CI has not finished on main yet");
});

test("without a refresh since the tag nothing is released", () => {
  for (const treeVersion of ["", "v0.9.1", "v1.0.0", "v2.0.0"]) {
    expect(Facts.with({ treeVersion }).waitsFor()).toEqual(["no lockfile refresh has passed CI on main since v1.0.0"]);
  }
});

test("it waits for the history scrub and for a release that is starting", () => {
  expect(Facts.with({ scrubbed: false }).waitsFor()).toHaveLength(1);
  expect(Facts.with({ releasing: true }).waitsFor()).toHaveLength(1);
});
