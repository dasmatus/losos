import { expect, test } from "bun:test";
import {
  checkFlakeRef as boxCheckFlakeRef,
  newestReleaseTag as boxNewestReleaseTag,
} from "./box-edge-box/bootstrap.ts";
import {
  checkFlakeRef as edgelessCheckFlakeRef,
  newestReleaseTag as edgelessNewestReleaseTag,
} from "./edgeless/bootstrap.ts";

type Release = { draft?: boolean; tag_name?: string };

const implementations = [
  { name: "box-edge-box", newest: boxNewestReleaseTag, check: boxCheckFlakeRef },
  { name: "edgeless", newest: edgelessNewestReleaseTag, check: edgelessCheckFlakeRef },
];

const releases: Release[] = [
  { tag_name: "v0.5.0" },
  { tag_name: "v0.8.0", draft: false },
  { tag_name: "v0.7.0" },
  { tag_name: "v0.6.0" },
];

const messy: Release[] = [
  { tag_name: "v9.9.9", draft: true },
  { tag_name: "v9.8.0-rc.1" },
  { tag_name: "main" },
  { tag_name: "1.2.3" },
  { tag_name: "v1.2" },
  { tag_name: "0123456789abcdef0123456789abcdef01234567" },
  { tag_name: "v0.9.0" },
  { tag_name: "v0.10.0" },
  { tag_name: "v0.9.9" },
  { draft: false },
];

for (const { name, newest, check } of implementations) {
  test(`${name}: skips drafts and non-semver tags and picks the highest semver`, () => {
    expect(newest(releases)).toBe("v0.8.0");
    expect(newest(messy)).toBe("v0.10.0");
    expect(newest([{ tag_name: "v9.9.9", draft: true }, { tag_name: "main" }])).toBeNull();
    expect(newest([])).toBeNull();
  });

  test(`${name}: accepts release tags and local paths`, () => {
    expect(check("github:dasmatus/losos/v0.8.0")).toBeNull();
    expect(check("github:dasmatus/losos/v0.10.2")).toBeNull();
    expect(check(".")).toBeNull();
    expect(check("./checkout")).toBeNull();
    expect(check("/tmp/losos")).toBeNull();
    expect(check("path:/tmp/losos")).toBeNull();
  });

  test(`${name}: rejects bare, branch, sha and other GitHub refs`, () => {
    for (const ref of [
      "github:dasmatus/losos",
      "github:dasmatus/losos/main",
      "github:dasmatus/losos/master",
      "github:dasmatus/losos/0123456789abcdef0123456789abcdef01234567",
      "github:dasmatus/losos/v0.8.0-rc.1",
      "github:dasmatus/losos?ref=v0.8.0",
    ]) {
      const error = check(ref);
      expect(error).not.toBeNull();
      expect(error).toContain("must name a tagged release");
    }
  });
}
