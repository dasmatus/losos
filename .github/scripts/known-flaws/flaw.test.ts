import { describe, expect, test } from "bun:test";
import { Sample } from "./sample.ts";

const holds = (flaw: ReturnType<typeof Sample.flaw>, version: string) => flaw.claims().some(({ range }) => range.holds(version));

describe("a flaw", () => {
  test("is serious from 7 up, or once it is used in attacks", () => {
    const scored = (baseScore: number) => ({ cvssMetricV40: [{ cvssData: { baseScore } }] });
    expect(Sample.flaw({ metrics: scored(7) }).serious()).toBe(true);
    expect(Sample.flaw({ metrics: scored(6.9) }).serious()).toBe(false);
    expect(Sample.flaw({ metrics: scored(2), cisaExploitAdd: "2026-12-20" }).serious()).toBe(true);
  });

  test("takes the NVD's range before the reporter's", () => {
    const flaw = Sample.flaw({ configurations: [Sample.cpe("cpe:2.3:a:demo:libdemo:*:*:*:*:*:*:*:*", "2.1")] });
    expect(holds(flaw, "2.0")).toBe(true);
    expect(holds(flaw, "2.3")).toBe(false);
  });

  test("leaves out a product of the same name from another collection", () => {
    expect(Sample.flaw({ configurations: [Sample.cpe("cpe:2.3:a:other:libdemo:*:*:*:*:*:go:*:*", "9")] }).claims()).toEqual([]);
    const plugin = { ...Sample.reported("libdemo", "0", "9").affectedData[0], collectionURL: "https://wordpress.org/plugins" };
    expect(Sample.flaw({ affected: [{ affectedData: [plugin] }] }).claims()).toEqual([]);
  });

  test("reads the kernel's list, which names what is safe", () => {
    const versions = [
      { version: "6.12", status: "affected" },
      { version: "0", lessThan: "6.12", status: "unaffected" },
      { version: "6.18.72", lessThanOrEqual: "6.18.*", status: "unaffected" },
      { version: "7.4", lessThanOrEqual: "*", status: "unaffected" },
    ];
    const flaw = Sample.flaw({ affected: [{ affectedData: [{ product: "Linux", defaultStatus: "affected", versions }] }] });
    expect(["6.6.9", "6.18.71", "6.18.72", "7.3.1", "7.4", "7.4.2"].map((version) => holds(flaw, version))).toEqual([false, true, false, true, false, false]);
  });
});
