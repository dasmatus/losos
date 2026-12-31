import { expect, test } from "bun:test";
import { Days, type Snapshot } from "../src/days";

function snapshot(day: string, since: number, found: number, missing: number): Snapshot {
  return { day, taken_at: `${day}T18:45:00Z`, since, found, missing };
}

test("a day is the difference to the snapshot before it", () => {
  const [first, second] = Days.between([
    snapshot("2026-12-30", 1_798_645_984, 1000, 500),
    snapshot("2026-12-31", 1_798_645_984, 1700, 700),
  ]);
  expect(first).toMatchObject({ from: "2026-12-30T15:53:04.000Z", found: 1000, ratio: 2 });
  expect(second).toMatchObject({ from: "2026-12-30T18:45:00Z", found: 700, missing: 200, ratio: 3.5 });
});

test("a proxy that began to count again is compared with zero", () => {
  const days = Days.between([snapshot("2026-12-30", 100, 1000, 500), snapshot("2026-12-31", 200, 30, 0)]);
  expect(days[1]).toMatchObject({ from: "1970-01-01T00:03:20.000Z", found: 30, missing: 0, ratio: null });
});

test("only counts are read from the proxy", () => {
  expect(Days.read({ since: 1, narinfo_hit: 2, narinfo_miss: 3 })).toEqual({ since: 1, found: 2, missing: 3 });
  expect(() => Days.read({ since: 1, narinfo_hit: "2", narinfo_miss: 3 })).toThrow("narinfo_hit");
});
