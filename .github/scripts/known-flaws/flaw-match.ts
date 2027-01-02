// Puts flaws next to the packages a system runs.

import type { Flaw } from "./flaw.ts";
import type { Package } from "./running-packages.ts";

/** What a flaw calls a product whose nixpkgs package has another name. */
enum OtherName {
  "linux-kernel" = "linux",
  "http-server" = "apache-httpd",
  synapse = "matrix-synapse",
  "stalwart-mail-server" = "stalwart",
  "docker-engine" = "moby",
  "xz-utils" = "xz",
  python = "python3",
  cpython = "python3",
  "the-gnu-c-library" = "glibc",
}

enum Variant {
  Ending = "-(minimal|headless|full|static|unwrapped|libs|lts)$",
}

/** One package, the systems that run it and the flaws its version has. */
export type Finding = {
  readonly name: string;
  readonly systems: ReadonlyMap<string, readonly string[]>;
  readonly flaws: readonly Flaw[];
};

type Running = { readonly system: string; readonly packages: readonly Package[] };
type Accepted = Readonly<Record<string, string>>;

export class FlawMatch {
  constructor(
    private readonly running: readonly Running[],
    private readonly accepted: Accepted,
    private readonly patchText: (path: string) => Promise<string>,
  ) {}

  static normal(name: string): string {
    return name.toLowerCase().trim().replace(/[\s_]+/g, "-").replace(new RegExp(Variant.Ending), "");
  }

  async findings(flaws: readonly Flaw[]): Promise<Finding[]> {
    const open = new Map<string, Map<string, Flaw>>();
    const systems = new Map<string, Map<string, Set<string>>>();
    const byName = this.byName();
    const wanted = flaws.filter((flaw) => flaw.serious() && !(flaw.id() in this.accepted));
    for (const flaw of wanted) {
      for (const { product, range } of flaw.claims()) {
        const name = FlawMatch.normal(product);
        for (const { system, one } of byName.get(OtherName[name as keyof typeof OtherName] ?? name) ?? []) {
          if (!range.holds(one.version) || (await this.patched(one, flaw))) continue;
          const key = FlawMatch.normal(one.name);
          FlawMatch.slot(open, key, () => new Map()).set(flaw.id(), flaw);
          FlawMatch.slot(FlawMatch.slot(systems, key, () => new Map()), system, () => new Set()).add(one.version);
        }
      }
    }
    return [...open].sort(([a], [b]) => a.localeCompare(b)).map(([name, found]) => {
      const where = [...(systems.get(name) ?? [])].map(([system, versions]) => [system, [...versions].sort()] as const);
      return { name, systems: new Map(where), flaws: [...found.values()].sort(FlawMatch.worstFirst) };
    });
  }

  private static worstFirst(a: Flaw, b: Flaw): number {
    return Number(b.exploited()) - Number(a.exploited()) || b.score() - a.score() || a.id().localeCompare(b.id());
  }

  private static slot<Key, Value>(map: Map<Key, Value>, key: Key, make: () => Value): Value {
    const value = map.get(key) ?? make();
    map.set(key, value);
    return value;
  }

  private byName(): Map<string, { system: string; one: Package }[]> {
    const names = new Map<string, { system: string; one: Package }[]>();
    for (const { system, packages } of this.running) {
      for (const one of packages) FlawMatch.slot(names, FlawMatch.normal(one.name), () => []).push({ system, one });
    }
    return names;
  }

  /** nixpkgs names a fix it carries in the patch's file name or its text. */
  private async patched(one: Package, flaw: Flaw): Promise<boolean> {
    for (const path of one.patches) {
      if (path.includes(flaw.id()) || (await this.patchText(path)).includes(flaw.id())) return true;
    }
    return false;
  }
}
