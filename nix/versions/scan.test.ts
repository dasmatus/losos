import { expect, test } from "bun:test";
import { HandVersions } from "./scan.ts";

test("a losos package that writes its version is found", () => {
  expect(HandVersions.inNix('pname = "losos-handbook";\n  version = "0.1.0";')).toEqual(["losos-handbook says 0.1.0"]);
  expect(HandVersions.inNix('pname = "losos-a";\n  # why\n  version = "1";')).toEqual(["losos-a says 1"]);
});

test("the release and other people's software pass", () => {
  expect(HandVersions.inNix('pname = "losos-stalwart";\n  version = "1.0.1";')).toEqual([]);
  expect(HandVersions.inNix('pname = "losos-handbook";\n  version = import ./release.nix;')).toEqual([]);
  expect(HandVersions.inNix('pname = "stalwart";\n  version = "1.0.1";')).toEqual([]);
});

test("a workspace package names no version", () => {
  expect(HandVersions.inPackage({ name: "handbook" })).toEqual([]);
  expect(HandVersions.inPackage({ name: "handbook", version: "0.0.0" })).toEqual(["handbook says 0.0.0"]);
});
