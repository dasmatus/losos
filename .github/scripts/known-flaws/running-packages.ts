// Which packages a NixOS system runs, read from its derivations without
// building it.
//
// What NixOS makes for one machine (units, scripts, settings) is in no public
// cache, so its inputs are followed. What cache.nixos.org has is followed
// through the references the cache lists, which are the paths it really needs.

import type { PublicCache } from "./public-cache.ts";

type Output = { readonly path?: string };
type Attributes = Readonly<Record<string, unknown>>;
export type Derivation = {
  readonly env: Attributes;
  readonly structuredAttrs?: Attributes | null;
  readonly inputs: { readonly drvs: Readonly<Record<string, { readonly outputs: readonly string[] }>> };
  readonly outputs: Readonly<Record<string, Output>>;
};

/** What only builds a package. Nothing in the finished package is from here. */
enum BuildOnly {
  Native = "nativeBuildInputs",
  Stdenv = "stdenv",
  Crates = "cargoDeps",
  Source = "src",
  Shell = "builder",
}

export type Package = { readonly name: string; readonly version: string; readonly patches: readonly string[] };

class Attribute {
  static package({ env, structuredAttrs }: Derivation): Package | null {
    const attributes = { ...env, ...structuredAttrs };
    const { pname, version } = attributes;
    if (typeof pname !== "string" || typeof version !== "string" || version === "") return null;
    return { name: pname, version, patches: Attribute.paths(attributes.patches) };
  }

  static paths(value: unknown): string[] {
    return String(value ?? "").match(/\/nix\/store\/[^\s,"]+/g) ?? [];
  }
}

export class RunningPackages {
  private readonly makers = new Map<string, Derivation>();

  constructor(
    private readonly derivations: Readonly<Record<string, Derivation>>,
    private readonly cache: PublicCache,
  ) {
    for (const derivation of Object.values(derivations)) {
      for (const path of this.paths(derivation)) this.makers.set(path, derivation);
    }
  }

  /** The packages behind every path the system `root` needs while it runs. */
  async of(root: string): Promise<Package[]> {
    const system = this.derivations[root];
    if (!system) throw new Error(`no derivation ${root}`);
    const seen = new Set<string>();
    let next = this.paths(system);
    while (next.length > 0) {
      const fresh = [...new Set(next)].filter((path) => !seen.has(path));
      for (const path of fresh) seen.add(path);
      const references = await this.cache.references(fresh);
      next = fresh.flatMap((path) => references.get(path) ?? this.inputs(path));
    }
    return this.packages(seen);
  }

  private packages(paths: ReadonlySet<string>): Package[] {
    const found = new Map<string, Package>();
    for (const path of paths) {
      const maker = this.makers.get(path);
      const one = maker && Attribute.package(maker);
      if (one) found.set(`${one.name} ${one.version}`, one);
    }
    return [...found.values()];
  }

  private inputs(path: string): string[] {
    const maker = this.makers.get(path);
    if (!maker) return [];
    const attributes = { ...maker.env, ...maker.structuredAttrs };
    const building = new Set(
      Object.values(BuildOnly).flatMap((key) => Attribute.paths(JSON.stringify(attributes[key] ?? ""))).map((full) => full.split("/")[3]),
    );
    const wanted = Object.entries(maker.inputs.drvs).flatMap(([name, { outputs }]) =>
      outputs.map((output) => this.derivations[name]?.outputs[output]?.path ?? ""),
    );
    return wanted.filter((input) => input !== "" && !building.has(input));
  }

  private paths({ outputs }: Derivation): string[] {
    return Object.values(outputs).flatMap(({ path }) => (path ? [path] : []));
  }
}
