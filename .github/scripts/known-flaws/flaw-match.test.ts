import { describe, expect, test } from "bun:test";
import { FlawMatch } from "./flaw-match.ts";
import { Sample } from "./sample.ts";

const match = (packages: ReturnType<typeof Sample.package>[], accepted = {}, patch = "") =>
  new FlawMatch([{ system: "box", packages }], accepted, async () => patch);

describe("matching", () => {
  test("finds the package and says where it runs", async () => {
    const libdemo = Sample.package("libdemo", "2.0");
    const both = new FlawMatch([{ system: "box", packages: [libdemo] }, { system: "edge gateway", packages: [libdemo] }], {}, async () => "");
    const [finding] = await both.findings([Sample.flaw()]);
    expect(finding.name).toBe("libdemo");
    expect([...finding.systems]).toEqual([["box", ["2.0"]], ["edge gateway", ["2.0"]]]);
  });

  test("leaves out a fixed version, another package and a mild flaw", async () => {
    expect(await match([Sample.package("libdemo", "2.5"), Sample.package("other", "2.0")]).findings([Sample.flaw()])).toEqual([]);
    expect(await match([Sample.package("libdemo", "2.0")]).findings([Sample.flaw({ metrics: {} })])).toEqual([]);
  });

  test("knows nixpkgs' other names and variants", async () => {
    const flaw = Sample.flaw({ affected: [Sample.reported("Linux Kernel", "1.0", "2.5"), Sample.reported("curl", "1.0", "2.5")] });
    const found = await match([Sample.package("linux", "2.0"), Sample.package("curl-minimal", "2.0")]).findings([flaw]);
    expect(found.map(({ name }) => name)).toEqual(["curl", "linux"]);
  });

  test("leaves out an accepted flaw and one nixpkgs patched", async () => {
    expect(await match([Sample.package("libdemo", "2.0")], { "CVE-2026-1000": "not built in" }).findings([Sample.flaw()])).toEqual([]);
    expect(await match([Sample.package("libdemo", "2.0", ["/nix/store/x-CVE-2026-1000.patch"])]).findings([Sample.flaw()])).toEqual([]);
    expect(await match([Sample.package("libdemo", "2.0", ["/nix/store/x-fix.patch"])], {}, "Fixes CVE-2026-1000").findings([Sample.flaw()])).toEqual([]);
  });

  test("puts a flaw used in attacks first", async () => {
    const used = Sample.flaw({ id: "CVE-2026-2000", metrics: {}, cisaExploitAdd: "2026-12-20" });
    const [{ flaws }] = await match([Sample.package("libdemo", "2.0")]).findings([Sample.flaw(), used]);
    expect(flaws.map((flaw) => flaw.id())).toEqual(["CVE-2026-2000", "CVE-2026-1000"]);
  });
});
