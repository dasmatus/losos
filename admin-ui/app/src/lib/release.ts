/* A LosOS release, read from its tag. */

/** As nix/version.nix writes it. */
export type Tag = `v${number}.${number}.${number}`;

export class Release {
  readonly #parts: readonly number[];

  private constructor(parts: readonly number[]) {
    this.#parts = parts;
  }

  /** A release candidate, `v1.2.0-rc.1`, counts as its release. */
  static of(tag: string): Release {
    const found = /^v(\d+)\.(\d+)\.(\d+)(-.+)?$/.exec(tag);
    if (found === null) throw new Error(`${tag} is not a release, such as v1.2.0`);
    return new Release(found.slice(1, 4).map(Number));
  }

  /** Whether this is `other` or a later one. */
  reaches(other: Release): boolean {
    for (const [at, part] of this.#parts.entries()) {
      const theirs = other.#parts[at] ?? 0;
      if (part !== theirs) return part > theirs;
    }
    return true;
  }
}
