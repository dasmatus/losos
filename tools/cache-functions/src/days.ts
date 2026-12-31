/** The proxy's totals as they were on one day. */
export interface Snapshot {
  day: string;
  taken_at: string;
  /** When the counting began, in seconds since 1970. */
  since: number;
  found: number;
  missing: number;
}

/** What was looked up between two snapshots. */
export interface Day {
  day: string;
  from: string;
  to: string;
  found: number;
  missing: number;
  /** Found paths for each missing one, null when none was missing. */
  ratio: number | null;
}

export class Days {
  /** Reads /stats.json, or throws when it is something else. */
  static read(json: Record<string, unknown>): Pick<Snapshot, "since" | "found" | "missing"> {
    const number = (name: string): number => {
      const value = json[name];
      if (typeof value === "number" && Number.isSafeInteger(value) && value >= 0) return value;
      throw new Error(`the proxy's ${name} is not a count`);
    };
    return {
      since: number("since"),
      found: number("narinfo_hit"),
      missing: number("narinfo_miss"),
    };
  }

  /**
   * The differences between snapshots, given oldest first. The first one, and
   * one after the proxy began to count again, is compared with zero.
   */
  static between(snapshots: Snapshot[]): Day[] {
    return snapshots.map((now, place) => {
      const before = snapshots[place - 1];
      const goesOn =
        before !== undefined && now.found >= before.found && now.missing >= before.missing;
      const found = now.found - (goesOn ? before.found : 0);
      const missing = now.missing - (goesOn ? before.missing : 0);
      return {
        day: now.day,
        from: goesOn ? before.taken_at : new Date(now.since * 1000).toISOString(),
        to: now.taken_at,
        found,
        missing,
        ratio: missing > 0 ? Math.round((100 * found) / missing) / 100 : null,
      };
    });
  }
}
