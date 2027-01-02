#!/usr/bin/env bun
// The name a new release gets as its title: a random adjective and noun,
// such as "Quiet river".
//
//   gh api "repos/OWNER/REPO/releases?per_page=100" | bun .github/scripts/release-name.ts
//
// Reads the releases there are on stdin, and draws no name one of them has.

import { randomInt } from "node:crypto";

export class ReleaseNames {
  constructor(
    private readonly adjectives: string[],
    private readonly nouns: string[],
  ) {}

  static async listed(): Promise<ReleaseNames> {
    const [adjectives, nouns] = await Promise.all(["adjectives", "nouns"].map((list) => ReleaseNames.words(list)));
    return new ReleaseNames(adjectives, nouns);
  }

  /** Every name that can be drawn. */
  all(): string[] {
    return this.adjectives.flatMap((adjective) => this.nouns.map((noun) => `${adjective[0].toUpperCase()}${adjective.slice(1)} ${noun}`));
  }

  /** A name no title in `taken` has. `below` gives a random whole number under its argument. */
  draw(taken: string[], below: (limit: number) => number = randomInt): string {
    const used = new Set(taken.map((title) => title.trim().toLowerCase()));
    const free = this.all().filter((name) => !used.has(name.toLowerCase()));
    if (free.length === 0) throw new Error("every release name is taken: add words to .github/scripts/release-names");
    return free[below(free.length)];
  }

  /** The words of one file, without its comments. */
  private static async words(list: string): Promise<string[]> {
    const text = await Bun.file(new URL(`release-names/${list}.txt`, import.meta.url)).text();
    return text.split("\n").filter((line) => line !== "" && !line.startsWith("#"));
  }
}

if (import.meta.main) {
  const releases = (await Bun.stdin.json()) as { name: string | null }[];
  console.log((await ReleaseNames.listed()).draw(releases.map((release) => release.name ?? "")));
}
