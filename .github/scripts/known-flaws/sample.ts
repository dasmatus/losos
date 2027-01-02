// Made-up flaws and packages for the tests.

import { Flaw, type FlawRecord } from "./flaw.ts";
import type { Package } from "./running-packages.ts";

export class Sample {
  static flaw(change: Partial<FlawRecord> = {}): Flaw {
    return new Flaw({
      id: "CVE-2026-1000",
      published: "2026-12-15T10:00:00.000",
      descriptions: [{ lang: "en", value: "A crafted name writes past a buffer. More words." }],
      metrics: { cvssMetricV31: [{ cvssData: { baseScore: 8.1 } }] },
      affected: [Sample.reported("libdemo", "1.0", "2.5")],
      ...change,
    });
  }

  static reported(product: string, from: string, before: string): NonNullable<FlawRecord["affected"]>[number] {
    return { affectedData: [{ product, versions: [{ version: from, lessThan: before, status: "affected", versionType: "semver" }] }] };
  }

  static cpe(criteria: string, before: string): NonNullable<FlawRecord["configurations"]>[number] {
    return { nodes: [{ cpeMatch: [{ vulnerable: true, criteria, versionEndExcluding: before }] }] };
  }

  static package(name: string, version: string, patches: string[] = []): Package {
    return { name, version, patches };
  }
}
