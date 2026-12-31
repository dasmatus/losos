import { Source } from "./source";
import type { Sql } from "./sql";

/** One release. Sizes are in bytes. */
export interface Release {
  release: string;
  listed_at: string;
  paths: number;
  unpacked: number;
  /** Paths our cache holds; cache.nixos.org serves the others. */
  ours: number;
  ours_download: number;
}

export interface Changes {
  since: string;
  added: number;
  removed: number;
  unpacked: number;
  ours: number;
  ours_download: number;
  /** The fifty largest new paths, without /nix/store and the hash. */
  largest: { name: string; unpacked: number; ours: boolean }[];
}

/** The table the proxy's `losos-ghcr-cache-list` writes for each release. */
export class ReleaseTable {
  readonly #sql: Sql;

  constructor(sql: Sql) {
    this.#sql = sql;
  }

  all(): Promise<Release[]> {
    return this.#sql.select<Release>(
      `SELECT release, max(listed_at) AS listed_at, count(*) AS paths,
        sum(nar_size) AS unpacked, count(narinfo) AS ours,
        coalesce(sum(file_size), 0) AS ours_download
      FROM losos_ghcr_cache_paths WHERE repository = $1 GROUP BY release`,
      [Source.Repository],
    );
  }

  /** What a box has to fetch when it goes from `since` to `release`. */
  async changes(release: string, since: string): Promise<Changes> {
    const [counted] = await this.#sql.select<Omit<Changes, "since" | "largest">>(
      `SELECT count(*) FILTER (WHERE release = $2) AS added,
        count(*) FILTER (WHERE release = $3) AS removed,
        coalesce(sum(nar_size) FILTER (WHERE release = $2), 0) AS unpacked,
        count(narinfo) FILTER (WHERE release = $2) AS ours,
        coalesce(sum(file_size) FILTER (WHERE release = $2), 0) AS ours_download
      FROM (${ReleaseTable.#differing()}) AS differing`,
      [Source.Repository, release, since],
    );
    if (!counted) throw new Error("the database counted nothing");
    const largest = await this.#sql.select<Changes["largest"][number]>(
      `SELECT regexp_replace(path, '^(/nix/store/)?[a-z0-9]{32}-', '') AS name,
        nar_size AS unpacked, narinfo IS NOT NULL AS ours
      FROM (${ReleaseTable.#differing()}) AS differing
      WHERE release = $2 ORDER BY nar_size DESC, path LIMIT 50`,
      [Source.Repository, release, since],
    );
    return { since, ...counted, largest };
  }

  /** The paths that only one of the releases $2 and $3 has. */
  static #differing(): string {
    return `SELECT max(release) AS release, max(path) AS path, max(nar_size) AS nar_size,
        max(narinfo) AS narinfo, max(file_size) AS file_size
      FROM losos_ghcr_cache_paths WHERE repository = $1 AND release IN ($2, $3)
      GROUP BY hash HAVING count(*) = 1`;
  }
}
